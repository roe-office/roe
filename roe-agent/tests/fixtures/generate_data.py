import os
import random
from datetime import datetime, timedelta
from openpyxl import Workbook

# 目标输出目录
TARGET_DIR = r"/tmp/test_xlsx"
os.makedirs(TARGET_DIR, exist_ok=True)

# 总参数配置
TOTAL_FILES = 10
TOTAL_ROWS = 1024  # 所有文件数据行总和（不含表头）
ROWS_PER_FILE = TOTAL_ROWS // TOTAL_FILES
REMAINDER = TOTAL_ROWS % TOTAL_FILES

CUSTOMERS = ["华为技术", "腾讯科技", "阿里巴巴", "字节跳动", "美团", "京东", "小米集团", "网易"]

# 用于记录埋点的具体位置，方便后续比对验证
injected_cases = []

current_row_id = 1
for file_idx in range(1, TOTAL_FILES + 1):
    wb = Workbook()
    ws = wb.active
    ws.title = "Sheet1"

    # 写入表头
    ws.append(["订单号", "客户", "金额", "日期"])

    # 本文件应写入的行数
    rows_this_file = ROWS_PER_FILE + (REMAINDER if file_idx == TOTAL_FILES else 0)

    for r in range(rows_this_file):
        excel_row_num = r + 2  # 第 1 行是表头

        # 默认正常数据
        order_no = f"ORD{20240000 + current_row_id}"
        customer = random.choice(CUSTOMERS)
        amount = round(random.uniform(100.0, 50000.0), 2)
        tx_date = (datetime(2024, 1, 1) + timedelta(days=random.randint(0, 300))).strftime("%Y-%m-%d")

        # ----------------------------------------------------
        # 埋点 1：文件 1，第 50 行 -> 订单号存为文本 "00123"（带前导零）
        # ----------------------------------------------------
        if file_idx == 1 and r == 50:
            order_no = "00123"
            cell = ws.cell(row=excel_row_num, column=1)
            cell.value = order_no
            cell.data_type = 's'  # 显式存为 Shared String
            injected_cases.append(f"文件 1 第 {excel_row_num} 行: 订单号 = '00123' (纯文本字符串)")
        else:
            ws.cell(row=excel_row_num, column=1, value=order_no)

        # 客户列
        ws.cell(row=excel_row_num, column=2, value=customer)

        # ----------------------------------------------------
        # 埋点 2：文件 3，第 20 行 -> 金额存为 35000，但元数据设为日期格式（模拟历史遗留格式污染）
        # ----------------------------------------------------
        if file_idx == 3 and r == 20:
            amount_cell = ws.cell(row=excel_row_num, column=3)
            amount_cell.value = 35000  # 底层数值就是 35000
            amount_cell.number_format = 'yyyy-mm-dd'  # 被误设了日期样式
            injected_cases.append(f"文件 3 第 {excel_row_num} 行: 金额 = 35000 (数值底层，但挂了日期样式)")

        # ----------------------------------------------------
        # 埋点 3：文件 5，第 80 行 -> 金额存为文本 "1,234.50"（带千分位和两位小数）
        # ----------------------------------------------------
        elif file_idx == 5 and r == 80:
            amount_cell = ws.cell(row=excel_row_num, column=3)
            amount_cell.value = "1,234.50"
            amount_cell.data_type = 's'  # 纯文本
            injected_cases.append(f"文件 5 第 {excel_row_num} 行: 金额 = '1,234.50' (带逗号纯文本)")
        else:
            ws.cell(row=excel_row_num, column=3, value=amount)

        # 日期列
        ws.cell(row=excel_row_num, column=4, value=tx_date)

        current_row_id += 1

    file_path = os.path.join(TARGET_DIR, f"orders_part_{file_idx:02d}.xlsx")
    wb.save(file_path)

print(f"✅ 生成成功！文件已保存至：{TARGET_DIR}")
print(f"📊 共生成 {TOTAL_FILES} 个文件，合计 {TOTAL_ROWS} 行数据。")
print("\n🔍 埋点脏数据位置记录：")
for case in injected_cases:
    print(f"  - {case}")
