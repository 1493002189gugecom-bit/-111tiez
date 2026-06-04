from __future__ import annotations

import math
import textwrap
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont


OUT = Path(r"E:\Tiez-1\report_work\figures_v2")
OUT.mkdir(parents=True, exist_ok=True)


FONT_CANDIDATES = [
    r"C:\Windows\Fonts\msyh.ttc",
    r"C:\Windows\Fonts\simhei.ttf",
    r"C:\Windows\Fonts\simsun.ttc",
]
FONT_PATH = next((path for path in FONT_CANDIDATES if Path(path).exists()), None)


def font(size: int) -> ImageFont.FreeTypeFont | ImageFont.ImageFont:
    if FONT_PATH:
        return ImageFont.truetype(FONT_PATH, size)
    return ImageFont.load_default()


F12 = font(24)
F13 = font(26)
F14 = font(28)
F16 = font(32)
F18 = font(36)
F22 = font(44)


def text_size(draw: ImageDraw.ImageDraw, text: str, fnt: ImageFont.ImageFont) -> tuple[int, int]:
    box = draw.textbbox((0, 0), text, font=fnt)
    return box[2] - box[0], box[3] - box[1]


def fit_lines(text: str, width: int, fnt: ImageFont.ImageFont, draw: ImageDraw.ImageDraw) -> list[str]:
    lines: list[str] = []
    for part in str(text).split("\n"):
        current = ""
        for ch in part:
            candidate = current + ch
            if text_size(draw, candidate, fnt)[0] <= width or not current:
                current = candidate
            else:
                lines.append(current)
                current = ch
        lines.append(current)
    return lines


def draw_center(
    draw: ImageDraw.ImageDraw,
    box: tuple[int, int, int, int],
    text: str,
    fnt: ImageFont.ImageFont = F12,
    fill: str = "#111827",
) -> None:
    x1, y1, x2, y2 = box
    lines = fit_lines(text, x2 - x1 - 26, fnt, draw)
    line_h = max(text_size(draw, "测试", fnt)[1], 22) + 8
    total_h = line_h * len(lines)
    y = y1 + ((y2 - y1) - total_h) / 2 + 3
    for line in lines:
        w, _ = text_size(draw, line, fnt)
        draw.text((x1 + ((x2 - x1) - w) / 2, y), line, font=fnt, fill=fill)
        y += line_h


def rounded(
    draw: ImageDraw.ImageDraw,
    box: tuple[int, int, int, int],
    text: str,
    fill: str = "#ffffff",
    outline: str = "#64748b",
    title: bool = False,
    radius: int = 16,
) -> None:
    draw.rounded_rectangle(box, radius=radius, fill=fill, outline=outline, width=3)
    draw_center(draw, box, text, F14 if title else F12)


def arrow(
    draw: ImageDraw.ImageDraw,
    start: tuple[int, int],
    end: tuple[int, int],
    color: str = "#334155",
    width: int = 4,
) -> None:
    draw.line([start, end], fill=color, width=width)
    ang = math.atan2(end[1] - start[1], end[0] - start[0])
    for delta in (math.pi * 0.83, -math.pi * 0.83):
        p = (end[0] + 18 * math.cos(ang + delta), end[1] + 18 * math.sin(ang + delta))
        draw.line([end, p], fill=color, width=width)


def title(draw: ImageDraw.ImageDraw, text: str) -> None:
    draw.text((60, 42), text, font=F22, fill="#0f172a")
    draw.line((60, 100, 1740, 100), fill="#cbd5e1", width=3)


def save_architecture() -> None:
    im = Image.new("RGB", (1800, 1100), "#f8fafc")
    d = ImageDraw.Draw(im)
    title(d, "Windows 剪切板工具总体架构")
    layers = [
        ("表现层 React + TypeScript", "历史列表、详情页、标签编辑、队列面板、AI 设置弹窗", 150, "#eff6ff"),
        ("Tauri Bridge 命令层", "invoke API、事件监听、clipboard-changed 通知", 330, "#f0f9ff"),
        ("Rust 业务服务层", "剪切板监听、图片附件、全局热键、队列粘贴、AI 摘要", 510, "#f0fdf4"),
        ("数据与外部服务层", "SQLite 本地库、attachments 图片目录、DeepSeek/OpenAI 接口", 690, "#fff7ed"),
    ]
    for name, desc, y, fill in layers:
        rounded(d, (100, y, 1700, y + 120), f"{name}\n{desc}", fill=fill, title=True)
    for y in (270, 450, 630):
        arrow(d, (900, y), (900, y + 55))
    modules = [
        ("ClipboardView", 160, 880),
        ("Repository", 440, 880),
        ("clipboard.rs", 720, 880),
        ("windows_hotkeys.rs", 1000, 880),
        ("ai.rs", 1280, 880),
    ]
    for name, x, y in modules:
        rounded(d, (x, y, x + 220, y + 90), name, fill="#ffffff")
    im.save(OUT / "architecture.png")


def save_usecase() -> None:
    im = Image.new("RGB", (1800, 1200), "#ffffff")
    d = ImageDraw.Draw(im)
    title(d, "用例模型：剪切板效率工具")
    d.ellipse((100, 290, 210, 400), outline="#111827", width=5)
    d.line((155, 400, 155, 560), fill="#111827", width=5)
    d.line((70, 470, 240, 470), fill="#111827", width=5)
    d.line((155, 560, 90, 710), fill="#111827", width=5)
    d.line((155, 560, 220, 710), fill="#111827", width=5)
    draw_center(d, (75, 735, 235, 790), "普通用户", F14)
    cases = [
        ("自动采集剪切板", 430, 170),
        ("搜索历史记录", 850, 170),
        ("复制/删除/清空", 1270, 170),
        ("置顶重要记录", 430, 360),
        ("维护标签", 850, 360),
        ("构建粘贴队列", 1270, 360),
        ("Alt+V 连续粘贴", 430, 550),
        ("预览图片记录", 850, 550),
        ("配置 AI 服务", 1270, 550),
        ("生成文本摘要", 650, 760),
        ("托盘显示与退出", 1080, 760),
    ]
    for txt, x, y in cases:
        d.ellipse((x, y, x + 300, y + 110), fill="#f8fafc", outline="#64748b", width=3)
        draw_center(d, (x, y, x + 300, y + 110), txt, F13)
        arrow(d, (250, 500), (x, y + 55), width=3)
    im.save(OUT / "usecase.png")


def save_activity() -> None:
    im = Image.new("RGB", (1700, 1700), "#f8fafc")
    d = ImageDraw.Draw(im)
    title(d, "活动图：剪切板采集、去重与界面刷新")
    x = 620
    steps = [
        ("启动应用并初始化 AppState", 160, "#ffffff"),
        ("创建数据目录与 attachments 目录", 310, "#ffffff"),
        ("打开 SQLite 并执行 migrate", 460, "#ffffff"),
        ("启动后台剪切板轮询线程", 610, "#ffffff"),
        ("读取系统剪切板内容", 760, "#ffffff"),
        ("判断内容类型：文本 / 文件路径 / 图片", 910, "#fefce8"),
        ("计算 content_hash 并生成 preview", 1060, "#ffffff"),
        ("写入新记录或更新已有记录 use_count", 1210, "#ffffff"),
        ("发送 clipboard-changed 事件", 1360, "#ffffff"),
        ("前端重新加载 history 与 queue", 1510, "#ffffff"),
    ]
    prev_bottom = None
    for txt, y, fill in steps:
        rounded(d, (x, y, x + 470, y + 86), txt, fill=fill)
        if prev_bottom is not None:
            arrow(d, (x + 235, prev_bottom), (x + 235, y))
        prev_bottom = y + 86
    rounded(d, (1150, 880, 1580, 1010), "图片分支：保存 PNG 附件\n数据库记录保存文件路径", fill="#eef6ff")
    arrow(d, (1090, 953), (1150, 945))
    arrow(d, (1365, 1010), (1090, 1103))
    rounded(d, (120, 880, 520, 1010), "文本分支：识别 Windows 路径\n普通文本归类为 text", fill="#f0fdf4")
    arrow(d, (620, 953), (520, 945))
    arrow(d, (320, 1010), (620, 1103))
    im.save(OUT / "activity.png")


def save_er() -> None:
    im = Image.new("RGB", (1800, 1300), "#ffffff")
    d = ImageDraw.Draw(im)
    title(d, "E-R 图：剪切板历史数据库模型")

    def table(x: int, y: int, w: int, h: int, name: str, fields: list[str], fill: str) -> None:
        d.rounded_rectangle((x, y, x + w, y + h), radius=18, fill=fill, outline="#475569", width=3)
        d.rectangle((x, y, x + w, y + 58), fill="#e2e8f0", outline="#475569", width=2)
        draw_center(d, (x, y, x + w, y + 58), name, F14)
        yy = y + 78
        for field in fields:
            d.text((x + 24, yy), field, font=F12, fill="#1f2937")
            yy += 38

    table(90, 160, 510, 560, "clipboard_entries", [
        "PK id",
        "content_type: text / file / image",
        "content: 原文或图片路径",
        "preview: 列表预览文本",
        "source_app / source_app_path",
        "timestamp: 捕获时间",
        "content_hash: 去重哈希",
        "is_pinned / pinned_order",
        "use_count / is_external",
    ], "#f8fafc")
    table(760, 180, 360, 260, "entry_tags", [
        "PK/FK entry_id",
        "PK/FK tag",
        "关系：一条记录可有多个标签",
        "删除记录时同步清理",
    ], "#f0fdf4")
    table(1320, 180, 360, 220, "tags", [
        "PK name",
        "color: 预留颜色字段",
        "按 name 去重",
    ], "#f0fdf4")
    table(760, 600, 390, 260, "paste_queue", [
        "PK position",
        "entry_id",
        "按 position 维护粘贴顺序",
        "Alt+V 后弹出队首",
    ], "#fff7ed")
    table(1320, 600, 360, 260, "settings", [
        "PK key",
        "value",
        "保存热键和 AI 配置",
        "API Key 仅本地保存",
    ], "#eff6ff")
    arrow(d, (600, 330), (760, 310))
    d.text((635, 280), "1 : N", font=F13, fill="#334155")
    arrow(d, (1120, 310), (1320, 290))
    d.text((1180, 255), "N : 1", font=F13, fill="#334155")
    arrow(d, (760, 700), (600, 540))
    d.text((620, 650), "队列引用记录", font=F13, fill="#334155")
    d.text((95, 760), "唯一约束：content_type + content_hash", font=F13, fill="#0f172a")
    im.save(OUT / "er.png")


def save_sequence() -> None:
    im = Image.new("RGB", (1900, 1250), "#ffffff")
    d = ImageDraw.Draw(im)
    title(d, "顺序图：AI 摘要生成与异常处理")
    actors = [
        ("用户", 150),
        ("ClipboardView", 430),
        ("api.ts", 690),
        ("Tauri Command", 960),
        ("Repository", 1230),
        ("AI 服务模块", 1490),
        ("DeepSeek/OpenAI", 1740),
    ]
    for label, x in actors:
        rounded(d, (x - 105, 150, x + 105, 215), label, fill="#f8fafc")
        d.line((x, 215, x, 1120), fill="#cbd5e1", width=3)
    msgs = [
        (0, 1, 290, "点击 AI Summary"),
        (1, 2, 380, "summarizeEntry(id)"),
        (2, 3, 470, "invoke summarize_clipboard_entry"),
        (3, 4, 560, "get_entry(id)"),
        (4, 3, 650, "返回 ClipboardEntry"),
        (3, 5, 740, "summarize_entry(repo, entry)"),
        (5, 4, 830, "读取 provider/base/model/api_key"),
        (5, 6, 920, "POST /chat/completions"),
        (6, 5, 1010, "choices[0].message.content"),
        (5, 1, 1100, "返回中文摘要并更新面板"),
    ]
    for a, b, y, label in msgs:
        xa, xb = actors[a][1], actors[b][1]
        arrow(d, (xa, y), (xb, y), width=3)
        tx = min(xa, xb) + 18
        d.text((tx, y - 34), label, font=F12, fill="#334155")
    rounded(d, (1130, 930, 1400, 1030), "若 entry 为 image\n直接返回不支持摘要", fill="#fff1f2", outline="#fb7185")
    im.save(OUT / "sequence_ai.png")


def save_class_diagram() -> None:
    im = Image.new("RGB", (1900, 1450), "#ffffff")
    d = ImageDraw.Draw(im)
    title(d, "类图：核心领域对象与模块关系")

    def cls(x: int, y: int, w: int, h: int, name: str, attrs: list[str], methods: list[str], fill: str) -> None:
        d.rounded_rectangle((x, y, x + w, y + h), radius=16, fill=fill, outline="#475569", width=3)
        d.rectangle((x, y, x + w, y + 58), fill="#e2e8f0", outline="#475569", width=2)
        draw_center(d, (x, y, x + w, y + 58), name, F14)
        sep = y + 58 + len(attrs) * 34 + 22
        d.line((x, sep, x + w, sep), fill="#94a3b8", width=2)
        yy = y + 76
        for a in attrs:
            d.text((x + 22, yy), a, font=F12, fill="#1f2937")
            yy += 34
        yy = sep + 18
        for m in methods:
            d.text((x + 22, yy), m, font=F12, fill="#1f2937")
            yy += 34

    cls(80, 160, 460, 470, "ClipboardEntry", [
        "+ id: i64",
        "+ content_type: ClipboardContentType",
        "+ content / preview: String",
        "+ timestamp / content_hash",
        "+ is_pinned / use_count",
        "+ tags: Vec<String>",
    ], [], "#f8fafc")
    cls(690, 160, 430, 360, "ClipboardContentType", [
        "Text",
        "File",
        "Image",
    ], [
        "content_type_key()",
        "preview_for()",
        "hash_content()",
    ], "#f0fdf4")
    cls(1310, 160, 500, 520, "Repository", [
        "- conn: Arc<Mutex<Connection>>",
    ], [
        "+ open() / migrate()",
        "+ upsert_clipboard()",
        "+ list_entries() / get_entry()",
        "+ set_entry_tags()",
        "+ set_queue() / pop_queue_front()",
        "+ set_setting() / get_setting()",
    ], "#eff6ff")
    cls(120, 760, 520, 440, "ClipboardView", [
        "+ entries",
        "+ query",
        "+ queueIds",
        "+ summaries",
    ], [
        "+ handleQueueToggle()",
        "+ render history/detail",
        "+ request AI summary",
    ], "#fff7ed")
    cls(740, 760, 430, 390, "AI 模块", [
        "+ AiSettings",
        "+ AiSettingsInput",
        "+ ChatRequest",
    ], [
        "+ connect_and_save()",
        "+ summarize_entry()",
        "+ send_chat_completion()",
    ], "#fef2f2")
    cls(1320, 820, 450, 330, "PasteQueue", [
        "+ queue ids",
        "+ position order",
    ], [
        "+ paste_next()",
        "+ write_text()",
        "+ emit clipboard-changed",
    ], "#f5f3ff")
    arrow(d, (540, 300), (690, 300))
    arrow(d, (1120, 340), (1310, 340))
    arrow(d, (380, 760), (330, 630))
    arrow(d, (980, 760), (1460, 680))
    arrow(d, (1320, 980), (1120, 980))
    im.save(OUT / "class_diagram.png")


def save_ui() -> None:
    im = Image.new("RGB", (1800, 1200), "#eef1f5")
    d = ImageDraw.Draw(im)
    title(d, "主界面运行结果示意")
    d.rectangle((70, 150, 1730, 1110), fill="#f7f8fa", outline="#cbd5e1", width=3)
    d.rectangle((70, 150, 600, 1110), fill="#ffffff", outline="#cbd5e1", width=3)
    d.text((110, 190), "Clipboard", font=F18, fill="#111827")
    d.rounded_rectangle((110, 260, 560, 320), radius=12, fill="#f8fafc", outline="#cbd5e1", width=2)
    d.text((145, 275), "Search history", font=F13, fill="#64748b")
    rows = [
        ("TEXT", "AI 摘要与标签生成", "Clipboard"),
        ("FILE", r"C:\Users\Public\Desktop\QQ.lnk", "Clipboard"),
        ("IMAGE", "Clipboard capture", "Clipboard"),
    ]
    for i, (kind, body, source) in enumerate(rows):
        y = 360 + i * 150
        d.rectangle((70, y, 600, y + 130), fill="#eaf2ff" if i == 0 else "#ffffff", outline="#e5e7eb", width=2)
        d.text((110, y + 22), kind, font=F13, fill="#1e3a8a")
        d.text((110, y + 58), body, font=F13, fill="#111827")
        d.text((110, y + 94), source, font=F12, fill="#64748b")
    d.text((660, 190), "TEXT", font=F13, fill="#334155")
    d.text((660, 240), "AI 摘要与标签生成", font=F18, fill="#111827")
    for i, label in enumerate(["Copy", "Pin", "Queue", "AI Summary", "Delete"]):
        x = 960 + i * 145
        d.rounded_rectangle((x, 185, x + 125, 245), radius=10, fill="#fff1f1" if label == "Delete" else "#f8fafc", outline="#cbd5e1", width=2)
        draw_center(d, (x, 185, x + 125, 245), label, F12)
    d.rounded_rectangle((660, 360, 1650, 500), radius=12, fill="#f7fbff", outline="#cbd8e8", width=2)
    d.text((700, 385), "AI Summary", font=F14, fill="#334155")
    d.text((700, 435), "摘要按需生成，不写入数据库；长文本自动换行，窗口缩小时区域内部滚动。", font=F13, fill="#1f2937")
    d.rounded_rectangle((660, 560, 1650, 960), radius=12, fill="#ffffff", outline="#cbd5e1", width=2)
    d.text((700, 590), "内容预览区域", font=F14, fill="#334155")
    d.text((700, 645), "支持文本、文件路径和图片预览。右侧详情页使用纵向布局，避免摘要框与正文重叠。", font=F13, fill="#111827")
    im.save(OUT / "ui_main.png")


if __name__ == "__main__":
    save_architecture()
    save_usecase()
    save_activity()
    save_er()
    save_sequence()
    save_class_diagram()
    save_ui()
    print(f"generated {len(list(OUT.glob('*.png')))} figures in {OUT}")
