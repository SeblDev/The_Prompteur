import sys
from reportlab.lib.pagesizes import A4
from reportlab.pdfgen import canvas
def song(path, title, pages):
    c = canvas.Canvas(path, pagesize=A4); W,H = A4
    for p in range(pages):
        y = H-70
        c.setFont("Helvetica-Bold", 20); c.drawString(60, y, f"{title}" + (f" (suite {p+1})" if p else "")); y -= 40
        for couplet in range(5):
            c.setFont("Helvetica-Bold", 11); c.drawString(60, y, f"[Couplet {couplet+1}]"); y -= 22
            for l in range(4):
                c.setFillColorRGB(0.8,0,0); c.setFont("Helvetica-Bold", 11)
                c.drawString(60, y, "Am            F             C          G"); y -= 14
                c.setFillColorRGB(0,0,0); c.setFont("Helvetica", 12)
                c.drawString(60, y, f"Voici la ligne {l+1} des paroles, page {p+1}, avec é à ç"); y -= 20
            y -= 8
        c.showPage()
    c.save()
base = sys.argv[1]
song(f"{base}/01 - Concert Gimont/01 - Hotel California.pdf", "Hotel California", 2)
song(f"{base}/01 - Concert Gimont/02 - Sweet Home.pdf", "Sweet Home", 1)
song(f"{base}/01 - Concert Gimont/10 - Rappel final avec un titre très long pour tester.pdf", "Rappel", 3)
song(f"{base}/02 - Bal/1 - Valse.pdf", "Valse", 1)
open(f"{base}/02 - Bal/2 - Cassé.pdf","w").write("pas un pdf")
