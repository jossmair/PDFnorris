"""Verify the identity, executable and PDF file association of a recipe MSIX."""
import argparse
import hashlib
import json
from pathlib import Path
import xml.etree.ElementTree as ET
import zipfile


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("package", type=Path)
    parser.add_argument("executable", type=Path)
    parser.add_argument("--version", required=True)
    args = parser.parse_args()
    namespaces = {
        "appx": "http://schemas.microsoft.com/appx/manifest/foundation/windows10",
        "uap": "http://schemas.microsoft.com/appx/manifest/uap/windows10",
    }

    def digest(data):
        return hashlib.sha256(data).hexdigest()

    with zipfile.ZipFile(args.package) as archive:
        manifest = ET.fromstring(archive.read("AppxManifest.xml"))
        identity = manifest.find("appx:Identity", namespaces)
        application = manifest.find(
            "appx:Applications/appx:Application[@Id='App']", namespaces
        )
        if identity is None or application is None:
            parser.error("Missing package identity or application")
        version = identity.get("Version")
        exe_entry = application.attrib["Executable"].replace("\\", "/")
        normalized_paths = {name.replace("\\", "/"): name for name in archive.namelist()}
        executable_hash = digest(archive.read(normalized_paths[exe_entry]))
        associations = application.findall(
            "appx:Extensions/uap:Extension[@Category='windows.fileTypeAssociation']"
            "/uap:FileTypeAssociation/uap:SupportedFileTypes/uap:FileType",
            namespaces,
        )
        pdf = any((node.text or "").strip().lower() == ".pdf" for node in associations)

    report = {
        "identity": identity.get("Name"),
        "package_version": version,
        "package_sha256": digest(args.package.read_bytes()),
        "payload_sha256": executable_hash,
        "payload_matches": executable_hash == digest(args.executable.read_bytes()),
        "pdf_association": pdf,
    }
    print(json.dumps(report, indent=2))
    return int(
        version != args.version
        or report["identity"] != "JossTice.PDFnorris"
        or not report["payload_matches"]
        or not pdf
    )


if __name__ == "__main__":
    raise SystemExit(main())
