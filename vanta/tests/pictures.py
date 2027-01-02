"""Prints the pictures the tests took as small base64 lines, so that they can be seen from the log alone."""
import base64, io, pathlib
from PIL import Image

for file in sorted(pathlib.Path("shots").glob("*.png")):
    picture, out = Image.open(file).convert("RGB"), io.BytesIO()
    picture.thumbnail((1000, 700))
    picture.save(out, "JPEG", quality=60)
    print("SHOT", file.stem, base64.b64encode(out.getvalue()).decode())
