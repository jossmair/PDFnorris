"""Generate deterministic, synthetic English and Spanish PDFs for UI capture."""
import argparse
from pathlib import Path


def literal(value):
    return "(" + value.replace("\\", "\\\\").replace("(", "\\(").replace(")", "\\)") + ")"


def make_pdf(path, lines):
    title, subtitle, *paragraphs = lines
    operations = [
        "0.95 0.97 1 rg 0 0 612 792 re f",
        "0.12 0.23 0.39 rg 0 657 612 135 re f",
        "1 1 1 rg",
        f"BT /F2 34 Tf 54 728 Td {literal(title)} Tj ET",
        f"BT /F1 17 Tf 54 687 Td {literal(subtitle)} Tj ET",
        "1 1 1 rg 41 251 530 350 re f",
        "0.86 0.33 0.10 rg 55 558 58 5 re f",
        "0.12 0.23 0.39 rg",
    ]
    for y, paragraph in zip((515, 468, 433, 386, 351, 307), paragraphs, strict=True):
        operations.append(f"BT /F1 15 Tf 55 {y} Td {literal(paragraph)} Tj ET")
    stream = ("\n".join(operations) + "\n").encode("cp1252")
    objects = [
        b"<< /Type /Catalog /Pages 2 0 R >>",
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources "
        b"<< /Font << /F1 4 0 R /F2 5 0 R >> >> /Contents 6 0 R >>",
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>",
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>",
        b"<< /Length " + str(len(stream)).encode() + b" >>\nstream\n" + stream + b"endstream",
    ]
    data = bytearray(b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n")
    offsets = []
    for index, obj in enumerate(objects, start=1):
        offsets.append(len(data))
        data.extend(f"{index} 0 obj\n".encode() + obj + b"\nendobj\n")
    xref_offset = len(data)
    data.extend(f"xref\n0 {len(objects) + 1}\n0000000000 65535 f \n".encode())
    data.extend(b"".join(f"{n:010d} 00000 n \n".encode() for n in offsets))
    data.extend(
        f"trailer\n<< /Size {len(objects) + 1} /Root 1 0 R >>\nstartxref\n{xref_offset}\n%%EOF\n".encode()
    )
    path.write_bytes(data)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    folder = parser.parse_args().directory
    folder.mkdir(parents=True, exist_ok=True)
    make_pdf(folder / "Sample fractions.pdf", [
        "Understanding fractions", "PDFnorris demo  /  Sample handout",
        "A fraction describes part of a whole.",
        "The denominator tells us how many equal parts there are.",
        "The numerator tells us how many of them we are using.",
        "Example: a whole is divided into four equal parts.",
        "If three parts are shaded, the shaded fraction is 3/4.",
        "Try it: draw a model that represents 2/5.",
    ])
    make_pdf(folder / "Fracciones de ejemplo.pdf", [
        "Comprender las fracciones", "Demostración de PDFnorris  /  Ficha de ejemplo",
        "Una fracción representa una parte de un todo.",
        "El denominador indica cuántas partes iguales hay.",
        "El numerador indica cuántas de esas partes usamos.",
        "Ejemplo: un todo se divide en cuatro partes iguales.",
        "Si coloreamos tres, la fracción coloreada es 3/4.",
        "Ahora tú: dibuja un modelo que represente 2/5.",
    ])


if __name__ == "__main__":
    main()
