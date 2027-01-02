#!/usr/bin/env python3
"""Generate a comic-styled SVG commit activity chart for this repository."""

from collections import Counter
from pathlib import Path
import subprocess

MAX_DAYS = 12
OUT_PATH = Path("assets/activity-comic.svg")


def collect_commit_counts() -> tuple[list[tuple[str, int]], int]:
    raw = subprocess.check_output(
        ["git", "log", "--format=%ad", "--date=short"],
        text=True,
    )
    dates = [line.strip() for line in raw.splitlines() if line.strip()]
    counts = Counter(dates)
    recent = sorted(counts.items())[-MAX_DAYS:]
    return recent, len(dates)


def build_svg(bars: list[tuple[str, int]], total_commits: int) -> str:
    width, height = 760, 290
    pad_left, pad_right, pad_top, pad_bottom = 56, 36, 76, 56
    plot_w = width - pad_left - pad_right
    plot_h = height - pad_top - pad_bottom
    max_val = max((count for _, count in bars), default=1)
    bar_colors = ["#e06b48", "#f2b84b", "#5aa9e6", "#7cb56b"]

    slot_w = plot_w / max(len(bars), 1)
    bar_w = min(38.0, slot_w * 0.64)

    elements: list[str] = []
    # Subtle comic halftone dots in plot background
    for gx in range(pad_left + 12, width - pad_right, 26):
        for gy in range(pad_top + 10, height - pad_bottom, 22):
            elements.append(f'<circle cx="{gx}" cy="{gy}" r="1.4" fill="#d9d1c2"/>')

    # Hand-drawn-feeling horizontal grid lines
    for frac in (0.25, 0.5, 0.75, 1.0):
        y = pad_top + plot_h * (1.0 - frac)
        val = round(max_val * frac)
        elements.append(
            f'<line x1="{pad_left}" y1="{y:.1f}" x2="{width - pad_right}" y2="{y:.1f}" '
            f'stroke="#18181b" stroke-width="1.2" stroke-dasharray="6,5" opacity="0.28"/>'
        )
        elements.append(
            f'<text x="{pad_left - 10}" y="{y + 4:.1f}" text-anchor="end" '
            f'font-family="Comic Sans MS, Trebuchet MS, sans-serif" font-size="12" '
            f'font-weight="700" fill="#18181b">{val}</text>'
        )

    # Axes
    y0 = pad_top + plot_h
    elements.append(
        f'<line x1="{pad_left}" y1="{pad_top - 4}" x2="{pad_left}" y2="{y0}" '
        f'stroke="#18181b" stroke-width="3" stroke-linecap="round"/>'
    )
    elements.append(
        f'<line x1="{pad_left}" y1="{y0}" x2="{width - pad_right + 4}" y2="{y0}" '
        f'stroke="#18181b" stroke-width="3" stroke-linecap="round"/>'
    )

    # Bars with comic ink outline + hard offset shadow
    for idx, (day, count) in enumerate(bars):
        bh = max(8.0, (count / max_val) * (plot_h - 6))
        cx = pad_left + idx * slot_w + slot_w / 2.0
        bx = cx - bar_w / 2.0
        by = y0 - bh
        color = bar_colors[idx % len(bar_colors)]
        short_day = day[5:]  # MM-DD
        tilt = -0.8 if idx % 2 == 0 else 0.8

        elements.append(
            f'<g transform="rotate({tilt:.1f} {cx:.1f} {y0:.1f})">'
            f'<rect x="{bx + 4:.1f}" y="{by + 4:.1f}" width="{bar_w:.1f}" height="{bh:.1f}" '
            f'rx="4" fill="#18181b"/>'
            f'<rect x="{bx:.1f}" y="{by:.1f}" width="{bar_w:.1f}" height="{bh:.1f}" '
            f'rx="4" fill="{color}" stroke="#18181b" stroke-width="2.6"/>'
            f'<text x="{cx:.1f}" y="{by - 6:.1f}" text-anchor="middle" '
            f'font-family="Comic Sans MS, Trebuchet MS, sans-serif" font-size="12" '
            f'font-weight="900" fill="#18181b">{count}</text>'
            f'</g>'
        )
        elements.append(
            f'<text x="{cx:.1f}" y="{y0 + 20:.1f}" text-anchor="middle" '
            f'font-family="Comic Sans MS, Trebuchet MS, sans-serif" font-size="11" '
            f'font-weight="700" fill="#18181b">{short_day}</text>'
        )

    body = "\n  ".join(elements)
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" width="{width}" height="{height}" role="img" aria-label="The Hunter repo commit activity chart">
  <!-- Hard comic drop shadow -->
  <rect x="10" y="10" width="{width - 14}" height="{height - 14}" rx="14" fill="#18181b"/>
  <!-- Cream comic card -->
  <rect x="4" y="4" width="{width - 14}" height="{height - 14}" rx="14" fill="#f2ede4" stroke="#18181b" stroke-width="3.5"/>
  <!-- Header badge -->
  <rect x="24" y="18" width="330" height="36" rx="8" fill="#18181b"/>
  <rect x="20" y="14" width="330" height="36" rx="8" fill="#e06b48" stroke="#18181b" stroke-width="2.8"/>
  <text x="34" y="38" font-family="Comic Sans MS, Trebuchet MS, sans-serif" font-size="17" font-weight="900" fill="#f2ede4">THE HUNTER — REPO ACTIVITY</text>
  <!-- Total commits comic pill -->
  <rect x="{width - 186}" y="18" width="160" height="34" rx="17" fill="#18181b"/>
  <rect x="{width - 190}" y="14" width="160" height="34" rx="17" fill="#f2b84b" stroke="#18181b" stroke-width="2.6"/>
  <text x="{width - 110}" y="36" text-anchor="middle" font-family="Comic Sans MS, Trebuchet MS, sans-serif" font-size="14" font-weight="900" fill="#18181b">{total_commits} COMMITS</text>
  {body}
  <text x="{width / 2:.0f}" y="{height - 14}" text-anchor="middle" font-family="Comic Sans MS, Trebuchet MS, sans-serif" font-size="11" font-weight="700" fill="#52525b">ACTIVE COMMIT DAYS (LAST {len(bars)}) · AUTO-UPDATED</text>
</svg>
"""


def main() -> None:
    bars, total_commits = collect_commit_counts()
    OUT_PATH.parent.mkdir(parents=True, exist_ok=True)
    OUT_PATH.write_text(build_svg(bars, total_commits), encoding="utf-8")


if __name__ == "__main__":
    main()
