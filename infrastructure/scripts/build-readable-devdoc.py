"""Render the authored DevDoc with bundled ReportLab; no product dependency."""
import html
import json
from pathlib import Path
import re

from reportlab.lib import colors
from reportlab.lib.enums import TA_LEFT
from reportlab.lib.pagesizes import A4
from reportlab.lib.styles import ParagraphStyle
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.platypus import SimpleDocTemplate, Paragraph, Spacer, Preformatted, Table, TableStyle

ROOT = Path(__file__).resolve().parents[2]
VERSION = json.loads((ROOT/'apps/desktop/package.json').read_text(encoding='utf-8'))['version']


def inline(text, pdf=False):
    value = html.escape(text)
    value = re.sub(r'\*\*(.+?)\*\*', r'<b>\1</b>', value)
    def link(match):
        target = match[2]
        if pdf and not target.startswith(('http:', 'https:', '#')):
            target = (ROOT/target).resolve().as_uri()
        return '<a href="' + html.escape(target, quote=True) + '">' + match[1] + '</a>'
    return re.sub(r'\[([^\]]+)\]\(([^)]+)\)', link, value)


def blocks(text):
    lines = text.splitlines(); result = []; index = 0
    while index < len(lines):
        line = lines[index].strip()
        if not line:
            index += 1; continue
        if line.startswith('```'):
            source = []; index += 1
            while index < len(lines) and not lines[index].startswith('```'):
                source.append(lines[index]); index += 1
            assert index < len(lines), 'Unclosed code fence'
            result.append(('code', '\n'.join(source)))
        elif line.startswith('# '): result.append(('title', line[2:]))
        elif line.startswith('## '): result.append(('heading', line[3:]))
        elif line.startswith('|'):
            rows = []
            while index < len(lines) and lines[index].strip().startswith('|'):
                row = [cell.strip() for cell in lines[index].strip().strip('|').split('|')]
                if not all(re.fullmatch(r':?-+:?', cell) for cell in row): rows.append(row)
                index += 1
            result.append(('table', rows)); continue
        elif re.match(r'^\d+\. ', line): result.append(('item', line))
        else:
            paragraph = [line]
            while index + 1 < len(lines) and lines[index + 1].strip() and not lines[index + 1].startswith(('#', '|', '```')) and not re.match(r'^\d+\. ', lines[index + 1]):
                index += 1; paragraph.append(lines[index].strip())
            result.append(('paragraph', ' '.join(paragraph)))
        index += 1
    return result


def main():
    parsed = blocks((ROOT/'DEV_DOC.md').read_text(encoding='utf-8'))
    headings = [value for kind, value in parsed if kind == 'heading']
    assert len(headings) == 14
    content = []; section = 0
    for kind, value in parsed:
        if kind == 'title': content.append('<h1>'+inline(value)+'</h1>')
        elif kind == 'heading':
            section += 1; content.append(f'<h2 id="section-{section}">'+inline(value)+'</h2>')
        elif kind == 'code': content.append('<pre><code>'+html.escape(value)+'</code></pre>')
        elif kind == 'table':
            content.append('<table><thead><tr>'+''.join('<th>'+inline(cell)+'</th>' for cell in value[0])+'</tr></thead><tbody>'+''.join('<tr>'+''.join('<td>'+inline(cell)+'</td>' for cell in row)+'</tr>' for row in value[1:])+'</tbody></table>')
        else: content.append('<p>'+inline(value)+'</p>')
    navigation = '<nav aria-label="Mục lục"><b>Mục lục</b>'+''.join(f'<a href="#section-{i+1}">{html.escape(title)}</a>' for i,title in enumerate(headings))+'</nav>'
    css = 'html{scroll-behavior:smooth}body{margin:0;background:#f5f7f5;color:#243b32;font:17px/1.7 Segoe UI,Arial,sans-serif}main{max-width:890px;margin:auto;background:white;padding:56px 62px}h1{font-size:34px;line-height:1.25;margin-top:0}h2{font-size:25px;margin:42px 0 16px;border-top:1px solid #dce5df;padding-top:26px;scroll-margin-top:20px}p{margin:0 0 17px}nav{padding:24px;background:#eef5f0;border-radius:8px;margin:28px 0}nav a{display:block;margin-top:7px}a{color:#17695b;text-decoration-thickness:1px;text-underline-offset:3px}table{border-collapse:collapse;width:100%;font-size:15px;margin:18px 0 24px}th,td{text-align:left;vertical-align:top;padding:12px;border:1px solid #dce5df;overflow-wrap:anywhere}th{background:#eef5f0}pre{background:#f2f5f3;padding:18px;font:14px/1.7 Consolas,monospace;white-space:pre-wrap;overflow-wrap:anywhere;border-radius:6px}@media(max-width:700px){main{padding:26px 20px}h1{font-size:28px}h2{font-size:23px}body{font-size:16px}}@media print{body{background:white}main{padding:0;max-width:none}nav{break-after:page}h2{break-after:avoid}table,pre{break-inside:avoid}}'
    title = next(value for kind,value in parsed if kind=='title')
    html_path=ROOT/'DEV_DOC.html'
    html_path.write_bytes(('<!doctype html><html lang="vi"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>'+html.escape(title)+'</title><style>'+css+'</style><main>'+content[0]+navigation+''.join(content[1:])+'</main></html>\n').encode())
    for name, filename in [('Guide','arial.ttf'),('Guide-Bold','arialbd.ttf')]:
        pdfmetrics.registerFont(TTFont(name,str(Path('C:/Windows/Fonts')/filename)))
    pdfmetrics.registerFontFamily('Guide',normal='Guide',bold='Guide-Bold',italic='Guide',boldItalic='Guide-Bold')
    body=ParagraphStyle('Body',fontName='Guide',fontSize=10.5,leading=16,spaceAfter=10,textColor=colors.HexColor('#243b32'),alignment=TA_LEFT,allowWidows=0,allowOrphans=0)
    heading=ParagraphStyle('Heading',parent=body,fontName='Guide-Bold',fontSize=16,leading=21,spaceBefore=19,spaceAfter=10,keepWithNext=True)
    cover=ParagraphStyle('Title',parent=heading,fontSize=25,leading=32,spaceAfter=22)
    cell=ParagraphStyle('Cell',parent=body,fontSize=9,leading=13,spaceAfter=0)
    code=ParagraphStyle('Code',fontName='Courier',fontSize=8,leading=12,spaceBefore=6,spaceAfter=12,backColor=colors.HexColor('#f2f5f3'),borderPadding=9)
    story=[]
    for kind,value in parsed:
        if kind in ['title','heading','paragraph','item']:
            style=cover if kind=='title' else heading if kind=='heading' else body
            story.append(Paragraph(inline(value,pdf=True),style))
            if kind=='title':
                story.append(Paragraph('Mục lục',heading))
                navigation_rows = [[Paragraph(inline(headings[i],pdf=True),cell), Paragraph(inline(headings[i+7],pdf=True),cell)] for i in range(7)]
                contents = Table(navigation_rows,colWidths=[252,253],hAlign='LEFT')
                contents.setStyle(TableStyle([('BACKGROUND',(0,0),(-1,-1),colors.HexColor('#eef5f0')),('VALIGN',(0,0),(-1,-1),'TOP'),('LEFTPADDING',(0,0),(-1,-1),10),('RIGHTPADDING',(0,0),(-1,-1),10),('TOPPADDING',(0,0),(-1,-1),5),('BOTTOMPADDING',(0,0),(-1,-1),5)]))
                story.extend([contents,Spacer(1,18)])
        elif kind=='code':story.append(Preformatted(value,code,maxLineLength=92))
        elif kind=='table':
            table=Table([[Paragraph(inline(v,pdf=True),cell) for v in row] for row in value],colWidths=[175,330],repeatRows=1,hAlign='LEFT')
            table.setStyle(TableStyle([('BACKGROUND',(0,0),(-1,0),colors.HexColor('#eef5f0')),('GRID',(0,0),(-1,-1),.4,colors.HexColor('#dce5df')),('VALIGN',(0,0),(-1,-1),'TOP'),('LEFTPADDING',(0,0),(-1,-1),9),('RIGHTPADDING',(0,0),(-1,-1),9),('TOPPADDING',(0,0),(-1,-1),7),('BOTTOMPADDING',(0,0),(-1,-1),7)]))
            story.extend([table,Spacer(1,12)])
    def footer(canvas,doc):
        canvas.saveState();canvas.setFont('Guide',8);canvas.setFillColor(colors.HexColor('#64776c'));canvas.drawString(45,25,f'TechSupply {VERSION} | Hướng dẫn sử dụng và phát triển');canvas.drawRightString(A4[0]-45,25,f'Trang {doc.page}');canvas.restoreState()
    output=ROOT/f'artifacts/deliverables/TechSupply-DevDoc-{VERSION}.pdf';output.parent.mkdir(parents=True,exist_ok=True)
    SimpleDocTemplate(str(output),pagesize=A4,rightMargin=45,leftMargin=45,topMargin=42,bottomMargin=44,title=title,author='TechSupply').build(story,onFirstPage=footer,onLaterPages=footer)
    print(json.dumps({'html':str(html_path),'pdf':str(output),'sections':len(headings),'source':'DEV_DOC.md'},ensure_ascii=False))


if __name__ == '__main__': main()
