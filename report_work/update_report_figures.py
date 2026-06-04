from __future__ import annotations

import shutil
import zipfile
from pathlib import Path

from docx import Document
from docx.shared import Cm, Pt
from docx.enum.text import WD_ALIGN_PARAGRAPH
from docx.oxml import OxmlElement
from docx.oxml.ns import qn


DESKTOP_DOCX = Path(r"C:\Users\Lenovo\Desktop\Windows剪切板工具软件工程课程上机报告.docx")
WORK_DOCX = Path(r"E:\Tiez-1\report_work\windows_clipboard_report_v2_work.docx")
FINAL_DOCX = Path(r"C:\Users\Lenovo\Desktop\Windows剪切板工具软件工程课程上机报告-修订版.docx")
FIG = Path(r"E:\Tiez-1\report_work\figures_v2")


def set_run_font(run, size=10.5, bold=False, name="宋体") -> None:
    run.font.name = name
    run._element.rPr.rFonts.set(qn("w:eastAsia"), name)
    run._element.rPr.rFonts.set(qn("w:ascii"), "Times New Roman")
    run._element.rPr.rFonts.set(qn("w:hAnsi"), "Times New Roman")
    run.font.size = Pt(size)
    run.bold = bold


def insert_paragraph_after(paragraph, text: str = ""):
    new_p = OxmlElement("w:p")
    paragraph._p.addnext(new_p)
    new_para = paragraph._parent.add_paragraph()
    new_para._p = new_p
    if text:
        new_para.add_run(text)
    return new_para


def add_caption_after(paragraph, text: str):
    caption = insert_paragraph_after(paragraph)
    caption.alignment = WD_ALIGN_PARAGRAPH.CENTER
    caption.paragraph_format.space_after = Pt(8)
    run = caption.add_run(text)
    set_run_font(run, size=10.5)
    return caption


def add_class_diagram(docx_in: Path, docx_out: Path) -> None:
    doc = Document(docx_in)
    anchor = None
    for para in doc.paragraphs:
        if para.text.strip().startswith("类设计遵循"):
            anchor = para
            break

    if anchor is None:
        doc.save(docx_out)
        return

    pic_para = insert_paragraph_after(anchor)
    pic_para.alignment = WD_ALIGN_PARAGRAPH.CENTER
    run = pic_para.add_run()
    run.add_picture(str(FIG / "class_diagram.png"), width=Cm(15.8))
    add_caption_after(pic_para, "图3-1 类图：核心领域对象与模块关系")
    doc.save(docx_out)


def replace_embedded_pngs(docx_path: Path, out_path: Path) -> None:
    replacements = {
        "word/media/image1.png": FIG / "architecture.png",
        "word/media/image2.png": FIG / "usecase.png",
        "word/media/image3.png": FIG / "activity.png",
        "word/media/image4.png": FIG / "er.png",
        "word/media/image5.png": FIG / "sequence_ai.png",
        "word/media/image6.png": FIG / "ui_main.png",
    }

    tmp = out_path.with_suffix(".tmp.docx")
    with zipfile.ZipFile(docx_path, "r") as src, zipfile.ZipFile(tmp, "w", zipfile.ZIP_DEFLATED) as dst:
        for item in src.infolist():
            if item.filename in replacements:
                dst.writestr(item, replacements[item.filename].read_bytes())
            else:
                dst.writestr(item, src.read(item.filename))
    shutil.copyfile(tmp, out_path)


def fix_captions(docx_path: Path) -> None:
    doc = Document(docx_path)
    replacements = {
        "图3-1 AI 摘要生成顺序图": "图3-2 AI 摘要生成顺序图",
        "图3-2 主界面布局示意图": "图3-3 主界面布局示意图",
    }
    for para in doc.paragraphs:
        text = para.text.strip()
        if text in replacements:
            para.text = ""
            run = para.add_run(replacements[text])
            set_run_font(run, size=10.5)
            para.alignment = WD_ALIGN_PARAGRAPH.CENTER
    doc.save(docx_path)


if __name__ == "__main__":
    add_class_diagram(DESKTOP_DOCX, WORK_DOCX)
    replace_embedded_pngs(WORK_DOCX, FINAL_DOCX)
    fix_captions(FINAL_DOCX)
    print(FINAL_DOCX)
