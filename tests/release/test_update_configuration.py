"""Exercise packaging trust boundaries with public, disposable fixtures only."""
import base64
import hashlib
import json
import os
from pathlib import Path
import plistlib
import runpy
import shutil
import subprocess
import tempfile
import types
import unittest
import xml.etree.ElementTree as ET
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]


class UpdateConfigurationTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        (self.root / 'script').mkdir()
        (self.root / 'updates').mkdir()
        for name in ('configure_updates.py', 'check_update_trust.py'):
            shutil.copyfile(ROOT / 'script' / name, self.root / 'script' / name)
        self.trust = dict(application_id='com.tlolabs.ewaf', repository='tlolabs/ewaf',
                          keys={'test': base64.b64encode(bytes(32)).decode()},
                          macos_team_id='TESTTEAM00')
        self.info = self.root / 'Info.plist'
        self.info.write_bytes(plistlib.dumps(dict(CFBundleIdentifier='com.tlolabs.ewaf',
                                                  SUPublicEDKey='stale', SUFeedURL='https://stale.invalid')))

    def run_script(self, name, **settings):
        (self.root / 'updates' / 'trust.json').write_text(json.dumps(self.trust))
        env = {key: value for key, value in os.environ.items()
               if key not in ('EWAF_PRODUCTION', 'EWAF_UPDATE_CHANNEL', 'EWAF_UPDATE_ARCH')}
        env.update(settings)
        args = [os.sys.executable, '-O', str(self.root / 'script' / name)]
        if name == 'configure_updates.py':
            args.append(str(self.info))
        return subprocess.run(args, env=env, capture_output=True, text=True)

    def test_development_removes_stale_production_trust(self):
        result = self.run_script('configure_updates.py')
        self.assertEqual(result.returncode, 0, result.stderr)
        info = plistlib.loads(self.info.read_bytes())
        self.assertNotIn('SUPublicEDKey', info)
        self.assertNotIn('SUFeedURL', info)

    def test_production_feed_is_architecture_bound_and_requires_signatures(self):
        for arch in ('arm64', 'x64'):
            result = self.run_script('configure_updates.py', EWAF_PRODUCTION='1', EWAF_UPDATE_ARCH=arch)
            self.assertEqual(result.returncode, 0, result.stderr)
            info = plistlib.loads(self.info.read_bytes())
            self.assertEqual(info['SUFeedURL'], f'https://github.com/tlolabs/ewaf/releases/latest/download/appcast-{arch}.xml')
            self.assertTrue(info['SURequireSignedFeed'])
            self.assertTrue(info['SURequireFeedBundleIdentifier'])
            self.assertFalse(info['SUAllowsPackageUpdates'])
            self.assertTrue(info['SUVerifyUpdateBeforeExtraction'])
            self.assertEqual(info['SUSignedFeedFailureExpirationInterval'], 0)
            self.assertFalse(info['SUAutomaticallyUpdate'])

    def test_invalid_key_and_unknown_architecture_fail_even_with_python_optimization(self):
        self.assertNotEqual(self.run_script('configure_updates.py', EWAF_PRODUCTION='1', EWAF_UPDATE_ARCH='universal').returncode, 0)
        self.trust['keys']['test'] = base64.b64encode(b'bad').decode()
        self.assertNotEqual(self.run_script('configure_updates.py', EWAF_PRODUCTION='1', EWAF_UPDATE_ARCH='arm64').returncode, 0)

    def test_windows_cannot_request_an_authenticated_receipt(self):
        artifact = self.root / 'not-a-trusted-package.zip'
        artifact.write_bytes(b'direct download fixture')
        result = subprocess.run([os.sys.executable, str(ROOT / 'script' / 'update_receipt.py'),
                                 str(artifact), '--platform', 'windows', '--arch', 'x64'],
                                capture_output=True, text=True)
        self.assertEqual(result.returncode, 2, result.stderr)
        self.assertIn('invalid choice', result.stderr)
        self.assertFalse(artifact.with_suffix('.zip.verified.json').exists())

    def test_authenticated_assembly_does_not_require_or_select_windows_packages(self):
        version, commit = '2.3.4', '1' * 40
        assets = self.root / 'assets'
        assets.mkdir()
        (self.root / 'updates' / 'trust.json').write_text(json.dumps(self.trust))
        for name, content in (('dependency-inventory.json', '{"rust_registry_packages":[]}'),
                              ('THIRD_PARTY_NOTICES.md', 'Test notice'), ('LICENSE', 'Test license')):
            (self.root / name).write_text(content)
        for platform, extension, signer, minimum_os in (
                ('macos', 'zip', 'TESTTEAM00', '14.0'),
                ('linux', 'AppImage', 'manifest-ed25519', '2.39')):
            for arch in ('x64', 'arm64'):
                artifact = assets / f'ewaf-{version}-{platform}-{arch}.{extension}'
                content = artifact.name.encode()
                artifact.write_bytes(content)
                receipt = dict(application_id=self.trust['application_id'], version=version,
                               source_commit=commit, platform=platform, architecture=arch,
                               minimum_os=minimum_os, format=extension, size=len(content),
                               sha256=hashlib.sha256(content).hexdigest(), signer=signer)
                artifact.with_suffix(artifact.suffix + '.verified.json').write_text(json.dumps(receipt))
        windows_zip = assets / f'EWAF-{version}-windows-x64.zip'
        windows_zip.write_bytes(b'unsigned manual fixture')

        # Stub external signer execution only. The Rust channel suite tests actual Ed25519
        # verification separately. This drives the release script without a live signer.
        def run_external(command, **kwargs):
            if command[0] == 'cargo' and 'sign' in command:
                Path(command[-1]).write_text(json.dumps({'key_id': 'test'}))

        env = dict(GITHUB_REF_NAME=f'v{version}', GITHUB_SHA=commit,
                   TLO_UPDATE_SIGNING_SEED=base64.b64encode(bytes(32)).decode())
        version_module = types.SimpleNamespace(ROOT=self.root, VERSION=version)
        with mock.patch.dict(os.environ, env), mock.patch.dict(os.sys.modules, {'version': version_module}), \
                mock.patch.object(os.sys, 'argv', ['build_update_release.py', str(assets)]), \
                mock.patch.object(subprocess, 'run', side_effect=run_external), \
                mock.patch.object(subprocess, 'check_output', return_value='fixture-signature'):
            runpy.run_path(str(ROOT / 'script' / 'build_update_release.py'), run_name='__main__')

        payload = json.loads((assets / 'update-payload.json').read_text())
        self.assertEqual({(a['platform'], a['architecture']) for a in payload['artifacts']},
                         {('macos', 'x64'), ('macos', 'arm64'), ('linux', 'x64'), ('linux', 'arm64')})
        for arch in ('arm64', 'x64'):
            feed = ET.parse(assets / f'appcast-{arch}.xml')
            bundle = feed.findtext('channel/{http://www.andymatuschak.org/xml-namespaces/sparkle}bundleIdentifier')
            self.assertEqual(bundle, self.trust['application_id'])
        self.assertEqual(windows_zip.read_bytes(), b'unsigned manual fixture')

    def test_production_update_trust_fails_closed(self):
        self.assertEqual(self.run_script('check_update_trust.py').returncode, 0)
        for field, invalid in (('keys', {}), ('macos_team_id', ''), ('repository', 'attacker/ewaf')):
            old = self.trust[field]
            self.trust[field] = invalid
            self.assertNotEqual(self.run_script('check_update_trust.py').returncode, 0, field)
            self.trust[field] = old


if __name__ == '__main__':
    unittest.main()
