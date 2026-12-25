#!/usr/bin/env python3
"""Generate a CycloneDX 1.6 SBOM for the zellij workspace from `cargo metadata`.

Usage:
    python3 sbom/generate.py <commit-sha> <output.json>

The root Cargo.lock covers every crate used by the example/distribution lockfile
(the latter is a synchronized subset), so one BOM describes the full dependency
graph of both manifests.
"""

import json
import os
import subprocess
import sys
import uuid
from datetime import datetime, timezone
from pathlib import Path


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__, file=sys.stderr)
        return 2
    commit, output = sys.argv[1], Path(sys.argv[2])
    cargo = os.environ.get("CARGO", "cargo")
    metadata = json.loads(
        subprocess.check_output(
            [cargo, "metadata", "--format-version", "1", "--locked"],
            text=True,
        )
    )

    pkg_by_id = {p["id"]: p for p in metadata["packages"]}
    refs = {}
    components = []
    for pkg_id, pkg in pkg_by_id.items():
        name, version = pkg["name"], pkg["version"]
        if pkg.get("source"):
            purl = f"pkg:cargo/{name}@{version}"
            ref = f"{purl}?package-id={pkg_id.split('#')[-1]}"
            comp = {
                "bom-ref": ref,
                "type": "library",
                "name": name,
                "version": version,
                "purl": purl,
                "externalReferences": [
                    {"type": "distribution", "url": pkg["source"]}
                ],
            }
        else:
            ref = f"path+{name}@{version}"
            comp = {
                "bom-ref": ref,
                "type": "application",
                "name": name,
                "version": version,
            }
        refs[pkg_id] = ref
        components.append(comp)

    components.sort(key=lambda c: (c["name"], c["version"], c["bom-ref"]))

    dependencies = []
    for node in metadata["resolve"]["nodes"]:
        depends_on = sorted({refs[d["pkg"]] for d in node.get("deps", []) if d["pkg"] in refs})
        dependencies.append({"ref": refs[node["id"]], "dependsOn": depends_on})
    dependencies.sort(key=lambda d: d["ref"])

    bom = {
        "$schema": "https://cyclonedx.org/bom-1.6.schema.json",
        "bomFormat": "CycloneDX",
        "specVersion": "1.6",
        "serialNumber": f"urn:uuid:{uuid.uuid4()}",
        "version": 1,
        "metadata": {
            "timestamp": datetime.now(timezone.utc).isoformat(),
            "tools": {
                "components": [
                    {
                        "type": "application",
                        "name": "sbom/generate.py (cargo metadata)",
                        "version": "1.0",
                    }
                ]
            },
            "component": {
                "bom-ref": f"zellij@{commit}",
                "type": "application",
                "name": "zellij",
                "version": commit,
                "purl": f"pkg:github/Terminal-Clients/zellij@{commit}",
            },
        },
        "components": components,
        "dependencies": dependencies,
    }
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(json.dumps(bom, indent=2, ensure_ascii=False) + "\n")
    print(
        f"Wrote {output}: {len(components)} components, "
        f"{len(dependencies)} dependency nodes"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
