#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
# Generează filmele de prezentare (27 de limbi): slide-uri randate cu Playwright, asamblate cu ffmpeg (xfade + zoom lent).
# Necesită: playwright (python), ffmpeg. Folosire: python3 tools/site/film.py [cod_limbă ...]
import json, subprocess, sys, os, base64, pathlib
root = pathlib.Path(__file__).resolve().parents[2]
D = json.loads(subprocess.check_output(['node', str(root/'tools/site/dump.mjs')], cwd=root))
only = sys.argv[1:]
RTL = {'yi'}
W, H, SL, XF = 1280, 720, 3.8, 0.6
def b64(p): return 'data:image/png;base64,' + base64.b64encode(open(root/'docs/shots'/p,'rb').read()).decode()
SHOTS = {n: b64(n) for n in os.listdir(root/'docs/shots') if n.endswith('.png')}
CSS = """
*{box-sizing:border-box}body{margin:0;width:1280px;height:720px;background:#e9eef0;color:#17232b;font:30px/1.45 system-ui,'Noto Sans','DejaVu Sans',sans-serif;overflow:hidden;position:relative}
.serif{font-family:'Iowan Old Style',Palatino,'Noto Serif','DejaVu Serif',Georgia,serif}
.c{position:absolute;inset:0;display:flex;align-items:center;justify-content:center;flex-direction:column;text-align:center;padding:0 110px}
h1{font-weight:600;font-size:66px;line-height:1.1;margin:24px 0 0;letter-spacing:-.01em}
p.l{font-size:36px;color:#3d4d57;max-width:1000px;margin:0;line-height:1.4}
.brand{position:absolute;top:34px;left:56px;font:700 28px/1 'DejaVu Serif',Georgia,serif;letter-spacing:.06em;color:#a81d2d}
body[dir=rtl] .brand{left:auto;right:56px}
.split{position:absolute;inset:0;display:grid;grid-template-columns:420px 1fr;gap:44px;align-items:center;padding:90px 56px 56px}
.split h2{overflow-wrap:anywhere;hyphens:auto;font:600 38px/1.15 'DejaVu Serif',Georgia,serif;margin:0 0 16px}.split p{font-size:27px;color:#3d4d57;margin:0;line-height:1.4}
.win{border-radius:14px;overflow:hidden;box-shadow:0 24px 50px -22px rgba(0,0,0,.5);border:1px solid #c3cfd4;background:#fff;align-self:center}
.win img{display:block;width:100%}
.bar{height:26px;background:#dfe6e9;display:flex;gap:8px;align-items:center;padding:0 12px}.bar i{width:11px;height:11px;border-radius:50%;background:#b7c3c9}
ul{list-style:none;padding:0;margin:0;max-width:1000px;text-align:start}li{padding:20px 0;border-bottom:1px solid #c3cfd4;font-size:30px;line-height:1.35}li:last-child{border:0}
.bd{border-inline-start:7px solid #1b6f63;padding:6px 36px;background:#f7f9f9;border-radius:10px}
.btn{margin-top:34px;background:#a81d2d;color:#fff;font-weight:600;font-size:36px;padding:20px 40px;border-radius:14px}
.c svg{width:100%;height:auto;display:block}
code{font:28px ui-monospace,Menlo,'DejaVu Sans Mono',monospace;background:#dde6e9;padding:8px 16px;border-radius:8px;margin-top:20px;direction:ltr}
"""
def page(lang, body):
    return f"<!doctype html><html lang='{lang}' dir='{'rtl' if lang in RTL else 'ltr'}'><meta charset=utf-8><style>{CSS}</style><body dir='{'rtl' if lang in RTL else 'ltr'}'>{body}</body></html>"
def split(t, k, shot):
    return f"<div class=brand>PECETE</div><div class=split><div><h2>{t['k'+k+'t']}</h2><p>{t['k'+k+'d']}</p></div><div class=win><div class=bar><i></i><i></i><i></i></div><img src='{SHOTS[shot]}'></div></div>"
SH = {1:'gui-01.png',2:'gui-02b.png',3:'gui-03b.png',4:'gui-04a.png',5:'gui-05b.png',6:'gui-06b.png',7:'gui-07a.png',8:'gui-08b.png',9:'gui-09a.png',10:'gui-10a.png'}
def stepslide(t, n, shot):
    return f"<div class=brand>PECETE</div><div class=split><div><h2>{t['s%dt'%n]}</h2><p>{t['s%dd'%n]}</p></div><div class=win><div class=bar><i></i><i></i><i></i></div><img src='{SHOTS[shot]}'></div></div>"
def slides(lang):
    t = D['S'][lang]
    return [
      f"<div class=c><div style='width:250px'>{D['seal']}</div><h1 class=serif>{t['tg']}</h1></div>",
      f"<div class=brand>PECETE</div><div class=c><p class=l>{t['le']}</p></div>",
      *[stepslide(t, n, SH[n]) for n in range(1, 11)],
      f"<div class=brand>PECETE</div><div class=c><h1 class=serif style='font-size:48px;margin:0 0 28px'>{t['sh']}</h1><div class=bd><ul><li>{t['h1']}</li><li>{t['h2']}</li><li>{t['h3']}</li></ul></div></div>",
      f"<div class=c><div style='width:170px'>{D['seal']}</div><h1 class=serif style='font-size:54px'>{t['tg']}</h1><div class=btn>{t['c1']}</div><code>github.com/chiuta/PECETE</code></div>",
    ]
from playwright.sync_api import sync_playwright
out = root/'docs/film'; tmp = pathlib.Path('/tmp/filmwork'); tmp.mkdir(exist_ok=True)
with sync_playwright() as p:
    b = p.chromium.launch(); pg = b.new_page(viewport={'width':W,'height':H})
    for code, name in D['langs']:
        if only and code not in only: continue
        files = []
        for i, html in enumerate(slides(code)):
            pg.set_content(page(code, html)); pg.wait_for_timeout(60)
            f = tmp/f'{code}-{i}.png'; pg.screenshot(path=str(f)); files.append(f)
        n = len(files); inp = []; flt = []
        for f in files: inp += ['-loop','1','-t',str(SL+XF),'-i',str(f)]
        for i in range(n):
            flt.append(f"[{i}:v]scale=1280:720,zoompan=z='min(zoom+0.0006,1.06)':d=1:s=1280x720:fps=25,format=yuv420p[v{i}]" if False else f"[{i}:v]format=yuv420p,fps=25[v{i}]")
        last = 'v0'; off = 0
        for i in range(1, n):
            off += SL; nxt = f'x{i}'
            flt.append(f"[{last}][v{i}]xfade=transition=fade:duration={XF}:offset={off:.2f}[{nxt}]"); last = nxt
        cmd = ['ffmpeg','-y','-loglevel','error',*inp,'-filter_complex',';'.join(flt),'-map',f'[{last}]','-c:v','libx264','-crf','30','-preset','veryfast','-pix_fmt','yuv420p','-movflags','+faststart',str(out/f'pecete-{code}.mp4')]
        subprocess.run(cmd, check=True)
        print(code, round((out/f'pecete-{code}.mp4').stat().st_size/1024), 'KB')
    b.close()
