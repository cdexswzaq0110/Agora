"""Package vscode/ as a .vsix (a zip in the Open Packaging Conventions layout) with the
standard library only — no npm, no vsce download.

    uv run scripts/package_vscode.py --portable -> VSIX + Windows V1 starter
    code --install-extension target/agora-vscode-<version>.vsix

Only the runtime files are shipped (package.json, extension.js, lib/, media/, README.md);
test/ stays out.
"""
import json
import sys
import zipfile
from pathlib import Path
from xml.sax.saxutils import escape

ROOT = Path(__file__).resolve().parent.parent
SRC = ROOT / "vscode"
SHIP = ["package.json", "extension.js", "README.md", "lib", "media"]

CONTENT_TYPES = """<?xml version="1.0" encoding="utf-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
<Default Extension=".json" ContentType="application/json"/>
<Default Extension=".js" ContentType="application/javascript"/>
<Default Extension=".css" ContentType="text/css"/>
<Default Extension=".svg" ContentType="image/svg+xml"/>
<Default Extension=".md" ContentType="text/markdown"/>
<Default Extension=".vsixmanifest" ContentType="text/xml"/>
</Types>
"""


def manifest(pkg: dict) -> str:
    v = lambda k: escape(str(pkg.get(k, "")))
    return f"""<?xml version="1.0" encoding="utf-8"?>
<PackageManifest Version="2.0.0" xmlns="http://schemas.microsoft.com/developer/vsx-schema/2011" xmlns:d="http://schemas.microsoft.com/developer/vsx-schema-design/2011">
  <Metadata>
    <Identity Language="en-US" Id="{v('name')}" Version="{v('version')}" Publisher="{v('publisher')}"/>
    <DisplayName>{v('displayName')}</DisplayName>
    <Description xml:space="preserve">{v('description')}</Description>
    <Categories>{escape(','.join(pkg.get('categories', [])))}</Categories>
    <GalleryFlags>Public</GalleryFlags>
    <Properties>
      <Property Id="Microsoft.VisualStudio.Code.Engine" Value="{escape(pkg['engines']['vscode'])}"/>
      <Property Id="Microsoft.VisualStudio.Code.ExtensionDependencies" Value=""/>
      <Property Id="Microsoft.VisualStudio.Code.ExtensionPack" Value=""/>
      <Property Id="Microsoft.VisualStudio.Code.ExtensionKind" Value="{escape(','.join(pkg.get('extensionKind', ['workspace'])))}"/>
      <Property Id="Microsoft.VisualStudio.Code.LocalizedLanguages" Value=""/>
    </Properties>
  </Metadata>
  <Installation><InstallationTarget Id="Microsoft.VisualStudio.Code"/></Installation>
  <Dependencies/>
  <Assets>
    <Asset Type="Microsoft.VisualStudio.Code.Manifest" Path="extension/package.json" Addressable="true"/>
    <Asset Type="Microsoft.VisualStudio.Services.Content.Details" Path="extension/README.md" Addressable="true"/>
  </Assets>
</PackageManifest>
"""


def main() -> int:
    pkg = json.loads((SRC / "package.json").read_text(encoding="utf-8"))
    files = []
    for item in SHIP:
        p = SRC / item
        if not p.exists():
            print(f"missing: {p}", file=sys.stderr)
            return 1
        files += [p] if p.is_file() else sorted(f for f in p.rglob("*") if f.is_file())
    out = ROOT / "target" / f"agora-vscode-{pkg['version']}.vsix"
    out.parent.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as z:
        z.writestr("[Content_Types].xml", CONTENT_TYPES)
        z.writestr("extension.vsixmanifest", manifest(pkg))
        for f in files:
            z.write(f, "extension/" + f.relative_to(SRC).as_posix())
        for item in ("SKILL.md", "LICENSE"):
            skill = "harness/grill-me/" + item
            z.write(ROOT / skill, "extension/" + skill)
    print(f"{out}  ({len(files) + 2} runtime files)")
    if "--portable" in sys.argv:
        bundle = ROOT / "target" / "Agora-V1-Windows.zip"
        # Explicit allowlist. Never include project state, model settings or user data.
        entries = [
            "agora.cjs", "LICENSE", "AGENTS.md", "CLAUDE.md", "pyproject.toml", "uv.lock",
            "docs/vscode-v1.md", "docs/v1-tools.md", "docs/adr/0001-cli-only-never-paid-api.md",
            "docs/devlog/2026-12-12-23-v1-acceptance.md",
            "scripts/tools.py", "scripts/tools.lock.json", "scripts/export-digest.mjs",
            "docs/film/index.html", "docs/film/film.js", "target/debug/agora-server.exe",
            ".agents/skills/agora-start/SKILL.md", ".agents/skills/agora-pm/SKILL.md",
            ".agents/skills/start/SKILL.md", ".agents/skills/start/agents/openai.yaml",
            ".claude/skills/start/SKILL.md", ".agora/agent.cjs", ".agora/workflow.md",
            "harness/grill-me/SKILL.md", "harness/grill-me/LICENSE", "vscode/lib/decisions.js",
            ".claude/commands/agora-start.md", ".claude/commands/agora-pm.md",
            "vscode/lib/client.js", "vscode/lib/team.js", "vscode/lib/harness.js",
            "vscode/lib/local-tools.js", "vscode/lib/roles.json", ".gitignore",
        ]
        with zipfile.ZipFile(bundle, "w", zipfile.ZIP_DEFLATED) as archive:
            archive.write(out, "Agora/" + out.name)
            guide = (ROOT / "docs/vscode-v1.md").read_text(encoding="utf-8")
            readme = (ROOT / "README.md").read_text(encoding="utf-8")
            intro = readme[readme.index("### 在 VS Code 對話直接開始"):readme.index("### 從原始碼建置與測試")]
            details = readme[readme.index("### 角色如何記住決策"):readme.index("## 原有功能目錄")]
            details = details.replace("[原生測試](vscode/test/native.mjs)", "原始碼中的 `vscode/test/native.mjs`")
            guide = guide.replace("## 第一次使用\n", "## 第一次使用\n\n" + intro)
            guide = guide.replace("../vscode/lib/", "vscode/lib/").replace("](v1-tools.md)", "](docs/v1-tools.md)")
            guide = guide.replace("](../README.md#", "](#")
            archive.writestr("Agora/README.md", guide + "\n## 工程手冊與驗收\n\n" + details)
            for entry in entries:
                archive.write(ROOT / entry, "Agora/" + entry)
        print(bundle)
    return 0


if __name__ == "__main__":
    sys.exit(main())
