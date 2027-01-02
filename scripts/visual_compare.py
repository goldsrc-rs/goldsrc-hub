#!/usr/bin/env python3
"""Minimal WinAPI window capture and BMP diff helper (stdlib + ctypes only).

Usage:
    python scripts/visual_compare.py --list
    python scripts/visual_compare.py --capture-title "Counter-Strike" --out orig.bmp
    python scripts/visual_compare.py --capture-title "GoldHub" --out rust.bmp
    python scripts/visual_compare.py --diff orig.bmp rust.bmp
"""

from __future__ import annotations

import argparse
import ctypes
from ctypes import wintypes
import math
import struct
import sys

user32 = ctypes.windll.user32
gdi32 = ctypes.windll.gdi32

PW_RENDERFULLCONTENT = 2
DIB_RGB_COLORS = 0
BI_RGB = 0
DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2 = ctypes.c_void_p(-4)


class RECT(ctypes.Structure):
    _fields_ = [
        ("left", wintypes.LONG),
        ("top", wintypes.LONG),
        ("right", wintypes.LONG),
        ("bottom", wintypes.LONG),
    ]


class BITMAPINFOHEADER(ctypes.Structure):
    _fields_ = [
        ("biSize", wintypes.DWORD),
        ("biWidth", wintypes.LONG),
        ("biHeight", wintypes.LONG),
        ("biPlanes", wintypes.WORD),
        ("biBitCount", wintypes.WORD),
        ("biCompression", wintypes.DWORD),
        ("biSizeImage", wintypes.DWORD),
        ("biXPelsPerMeter", wintypes.LONG),
        ("biYPelsPerMeter", wintypes.LONG),
        ("biClrUsed", wintypes.DWORD),
        ("biClrImportant", wintypes.DWORD),
    ]


class BITMAPINFO(ctypes.Structure):
    _fields_ = [
        ("bmiHeader", BITMAPINFOHEADER),
        ("bmiColors", wintypes.DWORD * 3),
    ]


def enable_dpi_awareness() -> None:
    try:
        user32.SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2)
    except AttributeError:
        user32.SetProcessDPIAware()


def list_windows() -> list[tuple[int, int, str]]:
    results: list[tuple[int, int, str]] = []
    enum_proc = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)

    def callback(hwnd: int, _lparam: int) -> bool:
        if not user32.IsWindowVisible(hwnd):
            return True
        length = user32.GetWindowTextLengthW(hwnd)
        if length <= 0:
            return True
        buf = ctypes.create_unicode_buffer(length + 1)
        user32.GetWindowTextW(hwnd, buf, length + 1)
        pid = wintypes.DWORD()
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(pid))
        results.append((int(hwnd), int(pid.value), buf.value))
        return True

    user32.EnumWindows(enum_proc(callback), 0)
    return results


def find_window(title_substr: str) -> tuple[int, int, str] | None:
    needle = title_substr.lower()
    for hwnd, pid, title in list_windows():
        if needle in title.lower():
            return (hwnd, pid, title)
    return None


def write_bmp_24(path: str, width: int, height: int, bgra: bytes) -> None:
    row_stride = (width * 3 + 3) & ~3
    padding = row_stride - width * 3
    pad_bytes = b"\x00" * padding
    pixel_data = bytearray(row_stride * height)
    for y in range(height):
        src_off = y * width * 4
        dst_off = (height - 1 - y) * row_stride
        row = bgra[src_off : src_off + width * 4]
        out_row = bytearray(width * 3)
        out_row[0::3] = row[0::4]
        out_row[1::3] = row[1::4]
        out_row[2::3] = row[2::4]
        pixel_data[dst_off : dst_off + width * 3] = out_row
        if padding:
            pixel_data[dst_off + width * 3 : dst_off + row_stride] = pad_bytes

    file_size = 54 + len(pixel_data)
    header = struct.pack(
        "<2sIHHI", b"BM", file_size, 0, 0, 54
    ) + struct.pack(
        "<IIIHHIIIIII",
        40,
        width,
        height,
        1,
        24,
        BI_RGB,
        len(pixel_data),
        2835,
        2835,
        0,
        0,
    )
    with open(path, "wb") as f:
        f.write(header)
        f.write(pixel_data)


def capture_window(hwnd: int, out_path: str) -> tuple[int, int, bool]:
    rect = RECT()
    if not user32.GetWindowRect(hwnd, ctypes.byref(rect)):
        raise RuntimeError(f"GetWindowRect failed for hwnd={hwnd}")
    width = rect.right - rect.left
    height = rect.bottom - rect.top
    if width <= 0 or height <= 0:
        raise RuntimeError(f"Invalid window size: {width}x{height}")

    hdc_win = user32.GetWindowDC(hwnd)
    hdc_mem = gdi32.CreateCompatibleDC(hdc_win)
    hbmp = gdi32.CreateCompatibleBitmap(hdc_win, width, height)
    old_obj = gdi32.SelectObject(hdc_mem, hbmp)
    try:
        ok = bool(user32.PrintWindow(hwnd, hdc_mem, PW_RENDERFULLCONTENT))
        if not ok:
            ok = bool(user32.PrintWindow(hwnd, hdc_mem, 0))

        bmi = BITMAPINFO()
        bmi.bmiHeader.biSize = ctypes.sizeof(BITMAPINFOHEADER)
        bmi.bmiHeader.biWidth = width
        bmi.bmiHeader.biHeight = -height  # top-down
        bmi.bmiHeader.biPlanes = 1
        bmi.bmiHeader.biBitCount = 32
        bmi.bmiHeader.biCompression = BI_RGB

        buf = ctypes.create_string_buffer(width * height * 4)
        gdi32.GetDIBits(hdc_mem, hbmp, 0, height, buf, ctypes.byref(bmi), DIB_RGB_COLORS)
        write_bmp_24(out_path, width, height, buf.raw)
        return width, height, ok
    finally:
        gdi32.SelectObject(hdc_mem, old_obj)
        gdi32.DeleteObject(hbmp)
        gdi32.DeleteDC(hdc_mem)
        user32.ReleaseDC(hwnd, hdc_win)


def read_bmp_24(path: str) -> tuple[int, int, bytes]:
    with open(path, "rb") as f:
        data = f.read()
    sig, _, _, _, offset = struct.unpack_from("<2sIHHI", data, 0)
    if sig != b"BM":
        raise ValueError(f"{path} is not a BMP file")
    _, width, height, _, bpp = struct.unpack_from("<IIIHH", data, 14)
    if bpp != 24:
        raise ValueError(f"{path} must be 24-bit BMP (got {bpp}-bit)")
    return width, abs(height), data[offset:]


def diff_bmp(path_a: str, path_b: str) -> int:
    wa, ha, pa = read_bmp_24(path_a)
    wb, hb, pb = read_bmp_24(path_b)
    if (wa, ha) != (wb, hb):
        print(f"Size mismatch: {path_a}={wa}x{ha} vs {path_b}={wb}x{hb}")
        return 2
    stride = (wa * 3 + 3) & ~3
    sq_sum = 0.0
    changed = 0
    total = wa * ha
    for y in range(ha):
        row_off = y * stride
        for x in range(wa):
            i = row_off + x * 3
            db = pa[i] - pb[i]
            dg = pa[i + 1] - pb[i + 1]
            dr = pa[i + 2] - pb[i + 2]
            if db or dg or dr:
                changed += 1
                sq_sum += db * db + dg * dg + dr * dr
    rmse = math.sqrt(sq_sum / (total * 3))
    pct = (changed / total) * 100.0
    print(f"Size={wa}x{ha} Changed={changed}/{total} ({pct:.2f}%) RMSE={rmse:.2f}")
    return 0


def main() -> int:
    if sys.platform != "win32":
        print("visual_compare.py requires Windows", file=sys.stderr)
        return 1

    enable_dpi_awareness()
    parser = argparse.ArgumentParser(description="WinAPI window capture & BMP diff helper")
    parser.add_argument("--list", action="store_true", help="List visible windows")
    parser.add_argument("--capture-title", help="Substring of window title to capture")
    parser.add_argument("--out", help="Output 24-bit BMP path")
    parser.add_argument("--diff", nargs=2, metavar=("BMP_A", "BMP_B"), help="Compare two 24-bit BMPs")
    args = parser.parse_args()

    if args.list:
        for hwnd, pid, title in list_windows():
            print(f"hwnd=0x{hwnd:X} pid={pid} title={title}")
        return 0

    if args.diff:
        return diff_bmp(args.diff[0], args.diff[1])

    if args.capture_title:
        if not args.out:
            parser.error("--out is required with --capture-title")
        found = find_window(args.capture_title)
        if not found:
            print(f"No visible window matching: {args.capture_title!r}", file=sys.stderr)
            return 1
        hwnd, pid, title = found
        w, h, ok = capture_window(hwnd, args.out)
        print(f"Captured={ok} hwnd=0x{hwnd:X} pid={pid} size={w}x{h} title={title!r} out={args.out}")
        return 0 if ok else 1

    parser.print_help()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
