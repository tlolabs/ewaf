#!/usr/bin/env python3
"""Collect the license texts distributed with the exact locked Rust dependencies."""
import json, subprocess
from pathlib import Path
root = Path(__file__).resolve().parent.parent
metadata = json.loads(subprocess.check_output(['cargo','metadata','--locked','--format-version','1'],cwd=root))
sections = ['# Rust third-party notices\n\nGenerated from Cargo.lock by script/generate_notices.py. Native platform runtime libraries also retain the notices included by their vendors/distribution packages.\n']
for package in sorted(metadata['packages'],key=lambda p:p['name']):
    if package['source'] is None: continue
    directory=Path(package['manifest_path']).parent
    files=sorted(p for p in directory.iterdir() if p.is_file() and p.name.upper().startswith(('LICENSE','COPYING','NOTICE')))
    sections.append('\n## '+package['name']+' '+package['version']+'\n\nLicense expression: '+(package['license'] or 'See upstream license')+'\n')
    for path in files:
        sections.append('\n### '+path.name+'\n\n```text\n'+'\n'.join(line.rstrip() for line in path.read_text(errors='replace').splitlines()).rstrip()+'\n```\n')
sections.append('\n## Sparkle 2.11.0 (macOS)\n\nUpstream license and bundled notices, from the checksum-pinned release archive:\n\n```text\n' + '\n'.join(line.rstrip() for line in (root/'updates/Sparkle-LICENSE.txt').read_text().splitlines()) + '\n```\n')
sections.append('\n# Qt 6 desktop presentation notices\n\nQt 6 libraries (QtCore, QtGui, QtWidgets, QtConcurrent) are dynamically linked under the terms of the GNU Lesser General Public License version 3 (LGPL-3.0-only) or GNU General Public License version 3 (GPL-3.0-only). See docs/LICENSE_AUDIT.md.\n')
if (root/'licenses/qt').exists():
    for path in sorted((root/'licenses/qt').iterdir()):
        if path.is_file():
            sections.append('\n## ' + path.name + '\n\n```text\n' + '\n'.join(line.rstrip() for line in path.read_text().splitlines()) + '\n```\n')
(root/'THIRD_PARTY_NOTICES.md').write_text(''.join(sections))
