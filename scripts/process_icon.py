from PIL import Image
import os
import shutil

src = r"C:\Users\sould\.cursor\projects\c-Users-sould-Desktop-compressor-and-emulator\assets\analogforge-icon-chromakey.png"
assets = r"C:\Users\sould\Desktop\compressor and emulator\assets"
icons_src = r"C:\Users\sould\Desktop\compressor and emulator\app-icon"
os.makedirs(assets, exist_ok=True)
os.makedirs(icons_src, exist_ok=True)

img = Image.open(src).convert("RGBA")
pixels = img.load()
w, h = img.size

out = Image.new("RGBA", (w, h))
op = out.load()
for y in range(h):
    for x in range(w):
        r, g, b, a = pixels[x, y]
        greenness = g - max(r, b)
        is_key = (g > 180 and greenness > 60) or (g > 200 and r < 80 and b < 80)
        if is_key:
            alpha = 0
            if greenness < 100:
                alpha = int(max(0, min(255, (100 - greenness) * 4)))
            op[x, y] = (r, g, b, alpha)
        else:
            if greenness > 20 and g > r and g > b:
                ng = int(min(g, (r + b) / 2 + 10))
                op[x, y] = (r, ng, b, a)
            else:
                op[x, y] = (r, g, b, a)

bbox = out.getbbox()
if bbox:
    pad = 40
    x0, y0, x1, y1 = bbox
    x0 = max(0, x0 - pad)
    y0 = max(0, y0 - pad)
    x1 = min(w, x1 + pad)
    y1 = min(h, y1 + pad)
    cropped = out.crop((x0, y0, x1, y1))
else:
    cropped = out

side = max(cropped.size)
square = Image.new("RGBA", (side, side), (0, 0, 0, 0))
ox = (side - cropped.size[0]) // 2
oy = (side - cropped.size[1]) // 2
square.paste(cropped, (ox, oy), cropped)

master = square.resize((1024, 1024), Image.Resampling.LANCZOS)
master_path = os.path.join(assets, "icon.png")
master.save(master_path, "PNG")

chroma_dst = os.path.join(assets, "icon-chromakey.png")
shutil.copy2(src, chroma_dst)

dark = Image.new("RGBA", (1024, 1024), (15, 17, 23, 255))
dark.paste(master, (0, 0), master)
dark.convert("RGB").save(os.path.join(assets, "icon-on-dark.png"), "PNG")

tauri_src = os.path.join(icons_src, "icon-1024.png")
master.save(tauri_src, "PNG")

# UI favicon / titlebar
public = r"C:\Users\sould\Desktop\compressor and emulator\public"
os.makedirs(public, exist_ok=True)
ui = master.resize((64, 64), Image.Resampling.LANCZOS)
ui.save(os.path.join(public, "app-icon.png"), "PNG")

print("wrote", master_path, master.size)
print("wrote", chroma_dst)
print("wrote", tauri_src)
print("bbox", bbox, "square", side)
