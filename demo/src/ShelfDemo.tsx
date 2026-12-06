import React from "react";
import {
  AbsoluteFill,
  Easing,
  interpolate,
  spring,
  useCurrentFrame,
  useVideoConfig,
} from "remotion";

const FONT =
  '"Segoe UI Variable", "Segoe UI", system-ui, -apple-system, sans-serif';

interface CardItem {
  id: string;
  title: string;
  subtitle: string;
  gradient: [string, string];
  kind: "image" | "stack" | "link" | "code";
  pinned?: boolean;
  count?: number;
}

const ITEMS: CardItem[] = [
  {
    id: "icon",
    title: "AppIcon-Final.png",
    subtitle: "2.4 MB · PNG · Design",
    gradient: ["#9b6bff", "#6e44e8"],
    kind: "image",
    pinned: true,
  },
  {
    id: "stack",
    title: "Q4-Deck.pdf + 2",
    subtitle: "3 files · 11.6 MB",
    gradient: ["#2dd4a8", "#0ea58c"],
    kind: "stack",
    count: 3,
  },
  {
    id: "link",
    title: "github.com/anomalyco/rune",
    subtitle: "Web link",
    gradient: ["#38bdf8", "#2563eb"],
    kind: "link",
    pinned: true,
  },
  {
    id: "code",
    title: "src/main.rs",
    subtitle: "18 KB · RS · shelf",
    gradient: ["#60a5fa", "#4f46e5"],
    kind: "code",
  },
];

const WinCaptionButtons: React.FC = () => (
  <div style={{ display: "flex", alignItems: "center", gap: 2 }}>
    {/* Minimize */}
    <div
      style={{
        width: 34,
        height: 28,
        display: "flex",
        alignItems: "center",
        justifyContent: "center",
      }}
    >
      <div style={{ width: 10, height: 1, background: "rgba(255,255,255,0.72)" }} />
    </div>
    {/* Maximize */}
    <div
      style={{
        width: 34,
        height: 28,
        display: "flex",
        alignItems: "center",
        justifyContent: "center",
      }}
    >
      <div
        style={{
          width: 9,
          height: 9,
          border: "1px solid rgba(255,255,255,0.72)",
          borderRadius: 1.5,
        }}
      />
    </div>
    {/* Close */}
    <div
      style={{
        width: 34,
        height: 28,
        display: "flex",
        alignItems: "center",
        justifyContent: "center",
      }}
    >
      <svg width={10} height={10} viewBox="0 0 10 10" stroke="rgba(255,255,255,0.78)" strokeWidth={1.2}>
        <path d="M1 1L9 9M9 1L1 9" />
      </svg>
    </div>
  </div>
);

const CategoryGlyph: React.FC<{ kind: CardItem["kind"]; size?: number }> = ({
  kind,
  size = 20,
}) => {
  const common = {
    width: size,
    height: size,
    viewBox: "0 0 24 24",
    fill: "none",
    stroke: "rgba(255,255,255,0.95)",
    strokeWidth: 1.85,
    strokeLinecap: "round" as const,
    strokeLinejoin: "round" as const,
  };
  switch (kind) {
    case "image":
      return (
        <svg {...common}>
          <rect x="3.5" y="4.5" width="17" height="15" rx="3" />
          <circle cx="9" cy="9.5" r="1.5" fill="white" stroke="none" />
          <path d="m5 17 4.5-4.5a1.5 1.5 0 0 1 2.1 0l2.2 2.2 1.6-1.6a1.5 1.5 0 0 1 2.1 0L20 15.6" />
        </svg>
      );
    case "stack":
      return (
        <svg {...common}>
          <path d="m12 4 8.5 4.25L12 12.5 3.5 8.25 12 4Z" />
          <path d="m3.5 12.25 8.5 4.25 8.5-4.25M3.5 16.25 12 20.5l8.5-4.25" />
        </svg>
      );
    case "link":
      return (
        <svg {...common}>
          <path d="M10 14a3.5 3.5 0 0 0 5 0l2.5-2.5a3.5 3.5 0 0 0-5-5L11 8M14 10a3.5 3.5 0 0 0-5 0L6.5 12.5a3.5 3.5 0 0 0 5 5L13 16" />
        </svg>
      );
    case "code":
      return (
        <svg {...common}>
          <path d="m8.5 8-4 4 4 4M15.5 8l4 4-4 4M13.5 6l-3 12" />
        </svg>
      );
  }
};

const Pointer: React.FC<{
  x: number;
  y: number;
  ghost?: string | null;
  ripple?: number;
}> = ({ x, y, ghost, ripple = 0 }) => (
  <div
    style={{
      position: "absolute",
      left: x,
      top: y,
      pointerEvents: "none",
      zIndex: 60,
    }}
  >
    {ripple > 0 && ripple < 1 && (
      <div
        style={{
          position: "absolute",
          left: -18 * ripple,
          top: -18 * ripple,
          width: 36 * ripple,
          height: 36 * ripple,
          borderRadius: "50%",
          border: `2px solid rgba(96, 175, 255, ${1 - ripple})`,
        }}
      />
    )}
    {ghost && (
      <div
        style={{
          position: "absolute",
          left: 16,
          top: 12,
          padding: "6px 12px",
          borderRadius: 10,
          background: "linear-gradient(180deg, #3b82f6, #2563eb)",
          border: "1px solid rgba(255,255,255,0.28)",
          boxShadow: "0 10px 24px rgba(37, 99, 235, 0.45)",
          color: "#fff",
          fontSize: 12,
          fontWeight: 600,
          whiteSpace: "nowrap",
        }}
      >
        {ghost}
      </div>
    )}
    <svg
      width={22}
      height={26}
      viewBox="0 0 22 26"
      style={{ filter: "drop-shadow(0 3px 6px rgba(0,0,0,0.45))" }}
    >
      <path
        d="M2 2L2 20L7 15.5L10.5 22.5L13.5 21L10 14L16.5 14L2 2Z"
        fill="#ffffff"
        stroke="#0f121a"
        strokeWidth="1.6"
        strokeLinejoin="round"
      />
    </svg>
  </div>
);

export const ShelfDemo: React.FC = () => {
  const frame = useCurrentFrame();
  const { fps } = useVideoConfig();

  const shelfEnter = spring({
    frame,
    fps,
    config: { damping: 18, stiffness: 140 },
  });

  const isDraggingIn = frame >= 36 && frame < 92;
  const dragInProgress = interpolate(frame, [36, 90], [0, 1], {
    extrapolateLeft: "clamp",
    extrapolateRight: "clamp",
    easing: Easing.inOut(Easing.cubic),
  });
  const shelfDropHover = isDraggingIn && dragInProgress > 0.56;
  const isPopulated = frame >= 92;
  const isGrid = frame >= 158;
  const isDraggingOut = frame >= 202 && frame < 254;
  const dragOutProgress = interpolate(frame, [202, 252], [0, 1], {
    extrapolateLeft: "clamp",
    extrapolateRight: "clamp",
    easing: Easing.inOut(Easing.cubic),
  });
  const browserHover = isDraggingOut && dragOutProgress > 0.62;
  const browserUploaded = frame >= 254;
  const isLight = frame >= 274;

  const gridSpring = spring({
    frame: Math.max(0, frame - 158),
    fps,
    config: { damping: 17, stiffness: 170 },
  });
  const uploadSpring = spring({
    frame: Math.max(0, frame - 254),
    fps,
    config: { damping: 15, stiffness: 180 },
  });
  const clickRipple = interpolate(frame, [154, 168], [0, 1], {
    extrapolateLeft: "clamp",
    extrapolateRight: "clamp",
  });

  // Layout anchors (leaving room for Windows 11 46px bottom taskbar)
  const shelfW = 342;
  const shelfH = 510;
  const shelfX = 1080 - shelfW - 30 + (1 - shelfEnter) * 44;
  const shelfY = 54;

  const pExplorer = { x: 248, y: 210 };
  const pShelfCenter = { x: shelfX + shelfW * 0.5, y: shelfY + 230 };
  const pGridBtn = { x: shelfX + 206, y: shelfY + 25 };
  const pGridCard = { x: shelfX + 94, y: shelfY + 178 };
  const pBrowserDrop = { x: 360, y: 448 };

  let cursorX = pExplorer.x;
  let cursorY = pExplorer.y;
  let ghost: string | null = null;

  if (frame < 36) {
    cursorX = pExplorer.x;
    cursorY = pExplorer.y;
  } else if (frame < 92) {
    cursorX = interpolate(dragInProgress, [0, 1], [pExplorer.x, pShelfCenter.x]);
    cursorY =
      interpolate(dragInProgress, [0, 1], [pExplorer.y, pShelfCenter.y]) -
      Math.sin(dragInProgress * Math.PI) * 38;
    ghost = "3 files · Q4-Deck.pdf + 2";
  } else if (frame < 156) {
    const u = interpolate(frame, [106, 150], [0, 1], {
      extrapolateLeft: "clamp",
      extrapolateRight: "clamp",
      easing: Easing.inOut(Easing.cubic),
    });
    cursorX = interpolate(u, [0, 1], [pShelfCenter.x, pGridBtn.x]);
    cursorY = interpolate(u, [0, 1], [pShelfCenter.y, pGridBtn.y]);
  } else if (frame < 202) {
    const u = interpolate(frame, [166, 198], [0, 1], {
      extrapolateLeft: "clamp",
      extrapolateRight: "clamp",
      easing: Easing.inOut(Easing.cubic),
    });
    cursorX = interpolate(u, [0, 1], [pGridBtn.x, pGridCard.x]);
    cursorY = interpolate(u, [0, 1], [pGridBtn.y, pGridCard.y]);
  } else if (frame < 254) {
    cursorX = interpolate(dragOutProgress, [0, 1], [pGridCard.x, pBrowserDrop.x]);
    cursorY =
      interpolate(dragOutProgress, [0, 1], [pGridCard.y, pBrowserDrop.y]) -
      Math.sin(dragOutProgress * Math.PI) * 42;
    ghost = "AppIcon-Final.png";
  } else {
    cursorX = pBrowserDrop.x;
    cursorY = pBrowserDrop.y;
  }

  let caption = "Floating above Windows 11  ·  Alt+Shift+Y";
  if (frame >= 36 && frame < 92) {
    caption = "1. Drag files from Explorer onto the floating Shelf";
  } else if (frame >= 92 && frame < 156) {
    caption = "2. Auto-stacked with layered depth & frosted glass dock";
  } else if (frame >= 156 && frame < 202) {
    caption = "3. Switch seamlessly between List & Visual Grid";
  } else if (frame >= 202 && frame < 254) {
    caption = "4. Drag straight out into any app or browser";
  } else if (frame >= 254) {
    caption = "Pure Rust + Rune  ·  Zero CPU at rest  ·  Light & Dark";
  }

  const shBg = isLight
    ? "linear-gradient(180deg, #f6f7fa 0%, #eceff5 100%)"
    : "linear-gradient(180deg, #1d2029 0%, #15171e 100%)";
  const shCard = isLight
    ? "linear-gradient(180deg, #ffffff 0%, #f9fafc 100%)"
    : "linear-gradient(180deg, #2b2f3c 0%, #242833 100%)";
  const shBorder = isLight ? "rgba(0,0,0,0.08)" : "rgba(255,255,255,0.09)";
  const shText = isLight ? "#181b24" : "#f3f5fa";
  const shMuted = isLight ? "#646d82" : "#9aa3b8";
  const shTrack = isLight ? "rgba(0,0,0,0.055)" : "rgba(0,0,0,0.32)";
  const shDock = isLight ? "rgba(255,255,255,0.84)" : "rgba(28,31,42,0.86)";

  return (
    <AbsoluteFill
      style={{
        fontFamily: FONT,
        background:
          "radial-gradient(ellipse 68% 58% at 54% 48%, rgba(37, 99, 235, 0.42), transparent 65%), radial-gradient(ellipse 52% 46% at 62% 36%, rgba(56, 189, 248, 0.28), transparent 60%), radial-gradient(ellipse 46% 42% at 40% 62%, rgba(79, 70, 229, 0.34), transparent 62%), linear-gradient(180deg, #070b18 0%, #0a1228 55%, #060913 100%)",
        overflow: "hidden",
      }}
    >
      {/* Windows 11 Bloom subtle ribbon petals */}
      <div
        style={{
          position: "absolute",
          left: 280,
          top: 90,
          width: 460,
          height: 360,
          borderRadius: "58% 42% 62% 38% / 44% 56% 44% 56%",
          background:
            "linear-gradient(135deg, rgba(59, 130, 246, 0.24), rgba(14, 165, 233, 0.14), rgba(99, 102, 241, 0.18))",
          filter: "blur(36px)",
          transform: "rotate(-14deg)",
        }}
      />

      {/* Step Caption Pill (Top-left over wallpaper) */}
      <div
        style={{
          position: "absolute",
          left: 36,
          top: 16,
          padding: "6px 14px",
          borderRadius: 999,
          background: "rgba(18, 22, 34, 0.82)",
          backdropFilter: "blur(12px)",
          border: "1px solid rgba(255,255,255,0.12)",
          color: "rgba(235, 240, 250, 0.94)",
          fontSize: 12,
          fontWeight: 600,
          zIndex: 15,
        }}
      >
        {caption}
      </div>

      {/* Background Window 1: Windows 11 File Explorer */}
      <div
        style={{
          position: "absolute",
          left: 36,
          top: 56,
          width: 504,
          height: 306,
          borderRadius: 10,
          background: "rgba(32, 32, 36, 0.94)",
          backdropFilter: "blur(24px)",
          border: "1px solid rgba(255,255,255,0.11)",
          boxShadow: "0 20px 55px rgba(0,0,0,0.52)",
          overflow: "hidden",
        }}
      >
        {/* Win11 Tabbed Titlebar */}
        <div
          style={{
            height: 36,
            paddingLeft: 10,
            background: "rgba(24, 24, 28, 0.9)",
            display: "flex",
            alignItems: "center",
            justifyContent: "space-between",
          }}
        >
          <div style={{ display: "flex", alignItems: "center", gap: 6, height: "100%" }}>
            <div
              style={{
                height: 28,
                marginTop: 8,
                padding: "0 12px",
                borderRadius: "7px 7px 0 0",
                background: "rgba(38, 39, 44, 0.98)",
                border: "1px solid rgba(255,255,255,0.08)",
                borderBottom: "none",
                display: "flex",
                alignItems: "center",
                gap: 8,
                fontSize: 12,
                color: "#f1f3f8",
                fontWeight: 500,
              }}
            >
              <div
                style={{
                  width: 13,
                  height: 10,
                  borderRadius: 2,
                  background: "linear-gradient(180deg, #fcd34d, #f59e0b)",
                }}
              />
              <span>Project Assets</span>
            </div>
            <span style={{ color: "rgba(255,255,255,0.5)", fontSize: 15, marginTop: 4 }}>+</span>
          </div>
          <WinCaptionButtons />
        </div>

        {/* Win11 Explorer Address Bar */}
        <div
          style={{
            height: 36,
            padding: "0 12px",
            background: "rgba(38, 39, 44, 0.98)",
            borderBottom: "1px solid rgba(255,255,255,0.07)",
            display: "flex",
            alignItems: "center",
            gap: 10,
            fontSize: 11.5,
            color: "#b4bac8",
          }}
        >
          <span>←</span>
          <span style={{ opacity: 0.45 }}>→</span>
          <div
            style={{
              flex: 1,
              height: 24,
              borderRadius: 5,
              background: "rgba(255,255,255,0.05)",
              border: "1px solid rgba(255,255,255,0.07)",
              padding: "0 10px",
              display: "flex",
              alignItems: "center",
              color: "#d4d9e4",
            }}
          >
            Home  ›  Design  ›  Project Assets
          </div>
        </div>

        {/* File Rows */}
        <div style={{ padding: "10px 12px", display: "flex", flexDirection: "column", gap: 6 }}>
          {[
            { name: "Q4-Deck.pdf", type: "PDF Document", size: "8.4 MB", color: "#ef5350", selected: true },
            { name: "Budget-2026.xlsx", type: "Excel Worksheet", size: "3.2 MB", color: "#34d399", selected: true },
            { name: "Notes.md", type: "Markdown File", size: "14 KB", color: "#60a5fa", selected: true },
            { name: "AppIcon-Final.png", type: "PNG Image", size: "2.4 MB", color: "#a78bfa", selected: false },
          ].map((f) => (
            <div
              key={f.name}
              style={{
                height: 44,
                borderRadius: 6,
                padding: "0 10px",
                display: "flex",
                alignItems: "center",
                gap: 11,
                background:
                  f.selected && frame >= 28 && frame < 92
                    ? "rgba(96, 165, 250, 0.16)"
                    : "rgba(255,255,255,0.025)",
                border:
                  f.selected && frame >= 28 && frame < 92
                    ? "1px solid rgba(96, 165, 250, 0.42)"
                    : "1px solid transparent",
                opacity: f.selected && isDraggingIn ? 0.42 : 1,
              }}
            >
              <div
                style={{
                  width: 24,
                  height: 24,
                  borderRadius: 5,
                  background: f.color,
                  opacity: 0.92,
                }}
              />
              <span style={{ flex: 1, fontSize: 12.5, fontWeight: 500, color: "#f1f4fa" }}>
                {f.name}
              </span>
              <span style={{ width: 110, fontSize: 11, color: "#8e96a8" }}>{f.type}</span>
              <span style={{ width: 54, textAlign: "right", fontSize: 11, color: "#8e96a8" }}>
                {f.size}
              </span>
            </div>
          ))}
        </div>
      </div>

      {/* Background Window 2: Windows 11 Edge / Browser Upload Target */}
      <div
        style={{
          position: "absolute",
          left: 96,
          top: 326,
          width: 536,
          height: 232,
          borderRadius: 10,
          background: "rgba(28, 29, 34, 0.96)",
          border: "1px solid rgba(255,255,255,0.12)",
          boxShadow: "0 24px 60px rgba(0,0,0,0.60)",
          overflow: "hidden",
        }}
      >
        <div
          style={{
            height: 36,
            paddingLeft: 10,
            background: "rgba(22, 23, 28, 0.95)",
            borderBottom: "1px solid rgba(255,255,255,0.07)",
            display: "flex",
            alignItems: "center",
            justifyContent: "space-between",
          }}
        >
          <div style={{ display: "flex", alignItems: "center", gap: 10, flex: 1, marginRight: 10 }}>
            <div
              style={{
                padding: "4px 10px",
                borderRadius: 6,
                background: "rgba(255,255,255,0.07)",
                fontSize: 11.5,
                fontWeight: 500,
                color: "#e6ebf5",
              }}
            >
              Workspace Upload
            </div>
            <div
              style={{
                flex: 1,
                height: 24,
                borderRadius: 12,
                background: "rgba(255,255,255,0.05)",
                border: "1px solid rgba(255,255,255,0.07)",
                display: "flex",
                alignItems: "center",
                padding: "0 10px",
                fontSize: 11,
                color: "#9aa3b8",
              }}
            >
              https://app.workspace.io/upload
            </div>
          </div>
          <WinCaptionButtons />
        </div>

        <div style={{ padding: 16, height: 196, boxSizing: "border-box" }}>
          <div
            style={{
              width: "100%",
              height: "100%",
              borderRadius: 10,
              border: browserUploaded
                ? "1.5px solid #34d399"
                : browserHover
                  ? "1.5px solid #60a5fa"
                  : "1.5px dashed rgba(255,255,255,0.18)",
              background: browserUploaded
                ? "rgba(16, 185, 129, 0.14)"
                : browserHover
                  ? "rgba(59, 130, 246, 0.16)"
                  : "rgba(255,255,255,0.02)",
              display: "flex",
              flexDirection: "column",
              alignItems: "center",
              justifyContent: "center",
              gap: 6,
              transform: browserUploaded
                ? `scale(${interpolate(uploadSpring, [0, 1], [0.97, 1])})`
                : "scale(1)",
            }}
          >
            <div
              style={{
                fontSize: 13.5,
                fontWeight: 600,
                color: browserUploaded
                  ? "#6ee7b7"
                  : browserHover
                    ? "#93c5fd"
                    : "#9aa3b8",
              }}
            >
              {browserUploaded
                ? "✓ Uploaded AppIcon-Final.png (2.4 MB)"
                : browserHover
                  ? "Release to upload AppIcon-Final.png"
                  : "Drop files here to upload"}
            </div>
            <div style={{ fontSize: 11.5, color: "rgba(154,163,184,0.65)" }}>
              {browserUploaded
                ? "Ready to share with your team"
                : "Drag straight from your floating Shelf"}
            </div>
          </div>
        </div>
      </div>

      {/* FLOATING SHELF LABEL */}
      <div
        style={{
          position: "absolute",
          left: shelfX,
          top: shelfY - 22,
          width: shelfW,
          textAlign: "center",
          fontSize: 10.5,
          fontWeight: 700,
          letterSpacing: "0.09em",
          color: "rgba(147, 197, 253, 0.90)",
          opacity: shelfEnter,
        }}
      >
        FLOATING SHELF · ALWAYS ON TOP
      </div>

      {/* FLOATING SHELF WINDOW */}
      <div
        style={{
          position: "absolute",
          left: shelfX,
          top: shelfY,
          width: shelfW,
          height: shelfH,
          borderRadius: 18,
          background: shBg,
          border: shelfDropHover
            ? "2px solid #3b82f6"
            : `1px solid ${isLight ? "rgba(0,0,0,0.12)" : "rgba(255,255,255,0.14)"}`,
          boxShadow: shelfDropHover
            ? "0 28px 70px rgba(0,0,0,0.65), 0 0 0 4px rgba(59,130,246,0.22)"
            : "0 28px 70px rgba(0,0,0,0.65), 0 2px 10px rgba(0,0,0,0.35)",
          overflow: "hidden",
          display: "flex",
          flexDirection: "column",
          opacity: shelfEnter,
          zIndex: 25,
        }}
      >
        {/* Shelf Header */}
        <div
          style={{
            height: 48,
            padding: "0 14px",
            display: "flex",
            alignItems: "center",
            justifyContent: "space-between",
          }}
        >
          <div style={{ display: "flex", alignItems: "center", gap: 9 }}>
            <div
              style={{
                width: 26,
                height: 26,
                borderRadius: 8,
                background: "linear-gradient(180deg, #3b82f6, #2563eb)",
                border: "1px solid rgba(255,255,255,0.25)",
                boxShadow: "0 3px 10px rgba(37,99,235,0.42)",
                display: "flex",
                alignItems: "center",
                justifyContent: "center",
              }}
            >
              <svg width={14} height={14} viewBox="0 0 24 24" fill="none" stroke="white" strokeWidth={2}>
                <rect x="3.5" y="4.5" width="17" height="15" rx="3.5" />
                <path d="M3.5 13.5h17M9.5 16.5h5" strokeLinecap="round" />
              </svg>
            </div>
            <span style={{ fontSize: 14.5, fontWeight: 700, color: shText }}>Shelf</span>
            {isPopulated && (
              <span style={{ fontSize: 12, fontWeight: 600, color: shMuted }}>
                {ITEMS.length}
              </span>
            )}
          </div>
          <div style={{ display: "flex", gap: 4 }}>
            {[
              { active: isGrid, label: "grid" },
              { active: false, label: "search" },
              { active: true, label: "pin" },
              { active: false, label: "settings" },
            ].map((b) => (
              <div
                key={b.label}
                style={{
                  width: 28,
                  height: 28,
                  borderRadius: 8,
                  display: "flex",
                  alignItems: "center",
                  justifyContent: "center",
                  background: b.active ? "rgba(59, 130, 246, 0.16)" : "transparent",
                  color: b.active ? "#3b82f6" : shMuted,
                }}
              >
                {b.label === "grid" && (
                  <svg width={14} height={14} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={2}>
                    <rect x="4" y="4" width="6.5" height="6.5" rx="1.5" />
                    <rect x="13.5" y="4" width="6.5" height="6.5" rx="1.5" />
                    <rect x="4" y="13.5" width="6.5" height="6.5" rx="1.5" />
                    <rect x="13.5" y="13.5" width="6.5" height="6.5" rx="1.5" />
                  </svg>
                )}
                {b.label === "search" && (
                  <svg width={14} height={14} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={2}>
                    <circle cx="11" cy="11" r="6.5" />
                    <path d="m19.5 19.5-3.4-3.4" strokeLinecap="round" />
                  </svg>
                )}
                {b.label === "pin" && (
                  <svg width={14} height={14} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={2}>
                    <path d="M12 17v5M9 10.8l-2 1.2v2h10v-2l-2-1.2V6h1V4H8v2h1v4.8Z" strokeLinecap="round" strokeLinejoin="round" />
                  </svg>
                )}
                {b.label === "settings" && (
                  <svg width={14} height={14} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={2}>
                    <path d="M4 7h4M12 7h8M4 17h10M18 17h2" strokeLinecap="round" />
                    <circle cx="10" cy="7" r="2.2" />
                    <circle cx="16" cy="17" r="2.2" />
                  </svg>
                )}
              </div>
            ))}
          </div>
        </div>

        {/* Drop Banner */}
        {shelfDropHover && (
          <div
            style={{
              margin: "0 14px 8px",
              height: 36,
              borderRadius: 12,
              background: "linear-gradient(180deg, #3b82f6, #2563eb)",
              border: "1px solid rgba(255,255,255,0.3)",
              boxShadow: "0 8px 22px rgba(37, 99, 235, 0.45)",
              display: "flex",
              alignItems: "center",
              justifyContent: "center",
              gap: 8,
              color: "#fff",
              fontSize: 12.5,
              fontWeight: 600,
            }}
          >
            Drop 3 files to stack
          </div>
        )}

        {/* Segmented Filter */}
        {isPopulated && (
          <div style={{ padding: "0 14px 8px" }}>
            <div
              style={{
                height: 32,
                padding: 3,
                borderRadius: 11,
                background: shTrack,
                border: `1px solid ${shBorder}`,
                display: "flex",
                gap: 2,
              }}
            >
              {["All", "Files", "Snippets", "Pinned"].map((tab, idx) => (
                <div
                  key={tab}
                  style={{
                    flex: 1,
                    borderRadius: 8,
                    display: "flex",
                    alignItems: "center",
                    justifyContent: "center",
                    fontSize: 11.5,
                    fontWeight: idx === 0 ? 600 : 500,
                    color: idx === 0 ? shText : shMuted,
                    background:
                      idx === 0
                        ? isLight
                          ? "#ffffff"
                          : "#363b4b"
                        : "transparent",
                    boxShadow:
                      idx === 0 ? "0 1px 4px rgba(0,0,0,0.22)" : "none",
                  }}
                >
                  {tab}
                </div>
              ))}
            </div>
          </div>
        )}

        {/* Body */}
        {!isPopulated ? (
          <div style={{ flex: 1, padding: "6px 16px 74px", display: "flex" }}>
            <div
              style={{
                flex: 1,
                borderRadius: 18,
                border: shelfDropHover
                  ? "1.5px dashed #3b82f6"
                  : `1.5px dashed ${isLight ? "rgba(0,0,0,0.16)" : "rgba(255,255,255,0.14)"}`,
                background: shelfDropHover
                  ? "rgba(59,130,246,0.10)"
                  : "rgba(0,0,0,0.14)",
                display: "flex",
                flexDirection: "column",
                alignItems: "center",
                justifyContent: "center",
                gap: 10,
              }}
            >
              <div style={{ position: "relative", width: 88, height: 68 }}>
                <div
                  style={{
                    position: "absolute",
                    left: 8,
                    top: 6,
                    width: 54,
                    height: 42,
                    borderRadius: 12,
                    background: "#232734",
                    border: "1px solid rgba(255,255,255,0.08)",
                  }}
                />
                <div
                  style={{
                    position: "absolute",
                    left: 22,
                    top: 15,
                    width: 56,
                    height: 44,
                    borderRadius: 13,
                    background: "linear-gradient(180deg, #2d3242, #242836)",
                    border: "1px solid rgba(255,255,255,0.14)",
                    boxShadow: "0 8px 20px rgba(0,0,0,0.35)",
                  }}
                />
                <div
                  style={{
                    position: "absolute",
                    left: 33,
                    top: 20,
                    width: 34,
                    height: 34,
                    borderRadius: 10,
                    background: "linear-gradient(180deg, #3b82f6, #2563eb)",
                    boxShadow: "0 5px 16px rgba(59,130,246,0.45)",
                    display: "flex",
                    alignItems: "center",
                    justifyContent: "center",
                  }}
                >
                  <svg width={16} height={16} viewBox="0 0 24 24" fill="none" stroke="white" strokeWidth={2}>
                    <path d="M12 15.5V4.5m0 0-4 4m4-4 4 4M4.5 16v1.5a2 2 0 0 0 2 2h11a2 2 0 0 0 2-2V16" strokeLinecap="round" strokeLinejoin="round" />
                  </svg>
                </div>
              </div>
              <div style={{ fontSize: 15, fontWeight: 650, color: shText }}>
                Drop anything here
              </div>
              <div style={{ fontSize: 12, color: shMuted }}>
                Files, folders & snippets stay ready
              </div>
            </div>
          </div>
        ) : isGrid ? (
          <div
            style={{
              flex: 1,
              padding: "4px 14px 74px",
              display: "grid",
              gridTemplateColumns: "1fr 1fr",
              gap: 10,
              alignContent: "start",
            }}
          >
            {ITEMS.map((item, idx) => {
              const s = spring({
                frame: Math.max(0, frame - 158 - idx * 3),
                fps,
                config: { damping: 16, stiffness: 180 },
              });
              const dimmed = isDraggingOut && idx === 0;
              return (
                <div
                  key={item.id}
                  style={{
                    position: "relative",
                    borderRadius: 16,
                    padding: "14px 10px",
                    background: shCard,
                    border: `1px solid ${shBorder}`,
                    boxShadow: isLight
                      ? "0 4px 12px rgba(0,0,0,0.06)"
                      : "0 6px 16px rgba(0,0,0,0.32)",
                    display: "flex",
                    flexDirection: "column",
                    alignItems: "center",
                    gap: 8,
                    opacity: dimmed ? 0.35 : s,
                    transform: `translateY(${(1 - s) * 12}px) scale(${0.95 + 0.05 * s})`,
                  }}
                >
                  {item.pinned && (
                    <div
                      style={{
                        position: "absolute",
                        left: 10,
                        top: 10,
                        width: 6,
                        height: 6,
                        borderRadius: "50%",
                        background: "#3b82f6",
                        boxShadow: "0 0 6px rgba(59,130,246,0.8)",
                      }}
                    />
                  )}
                  <div style={{ position: "relative" }}>
                    <div
                      style={{
                        width: 48,
                        height: 48,
                        borderRadius: 13,
                        background: `linear-gradient(180deg, ${item.gradient[0]}, ${item.gradient[1]})`,
                        border: "1px solid rgba(255,255,255,0.22)",
                        boxShadow: `0 4px 12px ${item.gradient[1]}55`,
                        display: "flex",
                        alignItems: "center",
                        justifyContent: "center",
                      }}
                    >
                      <CategoryGlyph kind={item.kind} size={23} />
                    </div>
                    {item.count && (
                      <div
                        style={{
                          position: "absolute",
                          right: -5,
                          top: -5,
                          width: 19,
                          height: 19,
                          borderRadius: "50%",
                          background: isLight ? "#181b24" : "#f5f7fb",
                          color: isLight ? "#fff" : "#181b24",
                          fontSize: 10,
                          fontWeight: 700,
                          display: "flex",
                          alignItems: "center",
                          justifyContent: "center",
                          boxShadow: "0 2px 5px rgba(0,0,0,0.35)",
                        }}
                      >
                        {item.count}
                      </div>
                    )}
                  </div>
                  <div style={{ width: "100%", textAlign: "center" }}>
                    <div
                      style={{
                        fontSize: 12,
                        fontWeight: 600,
                        color: shText,
                        overflow: "hidden",
                        textOverflow: "ellipsis",
                        whiteSpace: "nowrap",
                      }}
                    >
                      {item.title}
                    </div>
                    <div
                      style={{
                        fontSize: 10.5,
                        color: shMuted,
                        marginTop: 2,
                        overflow: "hidden",
                        textOverflow: "ellipsis",
                        whiteSpace: "nowrap",
                      }}
                    >
                      {item.subtitle}
                    </div>
                  </div>
                </div>
              );
            })}
          </div>
        ) : (
          <div
            style={{
              flex: 1,
              padding: "4px 14px 74px",
              display: "flex",
              flexDirection: "column",
              gap: 10,
            }}
          >
            {ITEMS.map((item, idx) => {
              const s = spring({
                frame: Math.max(0, frame - 92 - idx * 3),
                fps,
                config: { damping: 16, stiffness: 170 },
              });
              return (
                <div
                  key={item.id}
                  style={{
                    opacity: s,
                    transform: `translateY(${(1 - s) * 14}px)`,
                  }}
                >
                  <div
                    style={{
                      borderRadius: 14,
                      padding: "10px 11px",
                      background: shCard,
                      border: `1px solid ${shBorder}`,
                      boxShadow: isLight
                        ? "0 4px 12px rgba(0,0,0,0.06)"
                        : "0 5px 14px rgba(0,0,0,0.32)",
                      display: "flex",
                      alignItems: "center",
                      gap: 11,
                    }}
                  >
                    <div style={{ position: "relative", flexShrink: 0 }}>
                      <div
                        style={{
                          width: 40,
                          height: 40,
                          borderRadius: 11,
                          background: `linear-gradient(180deg, ${item.gradient[0]}, ${item.gradient[1]})`,
                          border: "1px solid rgba(255,255,255,0.22)",
                          boxShadow: `0 3px 10px ${item.gradient[1]}55`,
                          display: "flex",
                          alignItems: "center",
                          justifyContent: "center",
                        }}
                      >
                        <CategoryGlyph kind={item.kind} size={19} />
                      </div>
                      {item.count && (
                        <div
                          style={{
                            position: "absolute",
                            right: -4,
                            top: -4,
                            width: 18,
                            height: 18,
                            borderRadius: "50%",
                            background: isLight ? "#181b24" : "#f5f7fb",
                            color: isLight ? "#fff" : "#181b24",
                            fontSize: 10,
                            fontWeight: 700,
                            display: "flex",
                            alignItems: "center",
                            justifyContent: "center",
                          }}
                        >
                          {item.count}
                        </div>
                      )}
                    </div>
                    <div style={{ flex: 1, minWidth: 0 }}>
                      <div style={{ display: "flex", alignItems: "center", gap: 6 }}>
                        <span
                          style={{
                            fontSize: 13,
                            fontWeight: 600,
                            color: shText,
                            overflow: "hidden",
                            textOverflow: "ellipsis",
                            whiteSpace: "nowrap",
                          }}
                        >
                          {item.title}
                        </span>
                        {item.pinned && (
                          <span
                            style={{
                              width: 6,
                              height: 6,
                              borderRadius: "50%",
                              background: "#3b82f6",
                              boxShadow: "0 0 6px rgba(59,130,246,0.8)",
                              flexShrink: 0,
                            }}
                          />
                        )}
                      </div>
                      <div style={{ fontSize: 11, color: shMuted, marginTop: 2 }}>
                        {item.subtitle}
                      </div>
                    </div>
                  </div>
                  {item.kind === "stack" && (
                    <div
                      style={{
                        margin: "0 12px",
                        height: 5,
                        borderRadius: "0 0 8px 8px",
                        background: isLight ? "#e8ebf2" : "#1e222d",
                        border: `1px solid ${shBorder}`,
                        borderTop: "none",
                      }}
                    />
                  )}
                </div>
              );
            })}
          </div>
        )}

        {/* Frosted Floating Bottom Dock */}
        <div
          style={{
            position: "absolute",
            left: 14,
            right: 14,
            bottom: 12,
            height: 46,
            padding: "0 8px",
            borderRadius: 15,
            background: shDock,
            backdropFilter: "blur(18px)",
            border: `1px solid ${isLight ? "rgba(0,0,0,0.10)" : "rgba(255,255,255,0.14)"}`,
            boxShadow: "0 10px 26px rgba(0,0,0,0.34)",
            display: "flex",
            alignItems: "center",
            gap: 6,
          }}
        >
          <div
            style={{
              height: 30,
              padding: "0 12px",
              borderRadius: 10,
              background: "linear-gradient(180deg, #3b82f6, #2563eb)",
              color: "#fff",
              fontSize: 11.5,
              fontWeight: 600,
              display: "flex",
              alignItems: "center",
              gap: 5,
              boxShadow: "0 2px 8px rgba(37,99,235,0.4)",
            }}
          >
            + Add
          </div>
          <div
            style={{
              height: 30,
              padding: "0 11px",
              borderRadius: 10,
              background: shBorder,
              color: shText,
              fontSize: 11.5,
              fontWeight: 600,
              display: "flex",
              alignItems: "center",
              gap: 5,
            }}
          >
            Paste
          </div>
          <div style={{ flex: 1 }} />
          {isPopulated && (
            <span style={{ fontSize: 11.5, fontWeight: 500, color: shMuted, paddingRight: 6 }}>
              Clear
            </span>
          )}
        </div>
      </div>

      {/* Windows 11 Bottom Taskbar */}
      <div
        style={{
          position: "absolute",
          left: 0,
          right: 0,
          bottom: 0,
          height: 46,
          background: "rgba(22, 24, 32, 0.86)",
          backdropFilter: "blur(24px)",
          borderTop: "1px solid rgba(255,255,255,0.08)",
          display: "flex",
          alignItems: "center",
          justifyContent: "space-between",
          padding: "0 16px",
          zIndex: 40,
        }}
      >
        {/* Left Weather Widget */}
        <div style={{ display: "flex", alignItems: "center", gap: 8, width: 150 }}>
          <div
            style={{
              width: 18,
              height: 18,
              borderRadius: "50%",
              background: "linear-gradient(180deg, #fde047, #f59e0b)",
            }}
          />
          <div style={{ lineHeight: 1.15 }}>
            <div style={{ fontSize: 11, fontWeight: 600, color: "#eef2f9" }}>12°C</div>
            <div style={{ fontSize: 10, color: "#9aa3b8" }}>Osaka</div>
          </div>
        </div>

        {/* Center Windows 11 Taskbar Icons */}
        <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
          {/* Windows 11 4-pane Start Icon */}
          <div
            style={{
              width: 34,
              height: 34,
              borderRadius: 6,
              display: "flex",
              alignItems: "center",
              justifyContent: "center",
            }}
          >
            <div style={{ display: "grid", gridTemplateColumns: "9px 9px", gap: 2 }}>
              <div style={{ width: 9, height: 9, borderRadius: 1, background: "#38bdf8" }} />
              <div style={{ width: 9, height: 9, borderRadius: 1, background: "#3b82f6" }} />
              <div style={{ width: 9, height: 9, borderRadius: 1, background: "#2563eb" }} />
              <div style={{ width: 9, height: 9, borderRadius: 1, background: "#1d4ed8" }} />
            </div>
          </div>

          {/* Search Pill */}
          <div
            style={{
              width: 120,
              height: 28,
              borderRadius: 14,
              background: "rgba(255,255,255,0.08)",
              border: "1px solid rgba(255,255,255,0.08)",
              display: "flex",
              alignItems: "center",
              padding: "0 10px",
              gap: 6,
              fontSize: 11,
              color: "#aeb6c8",
            }}
          >
            <svg width={12} height={12} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={2}>
              <circle cx="11" cy="11" r="7" />
              <path d="m20 20-3.5-3.5" strokeLinecap="round" />
            </svg>
            <span>Search</span>
          </div>

          {/* File Explorer Icon */}
          <div
            style={{
              width: 34,
              height: 34,
              borderRadius: 6,
              background: "rgba(255,255,255,0.06)",
              display: "flex",
              flexDirection: "column",
              alignItems: "center",
              justifyContent: "center",
              position: "relative",
            }}
          >
            <div
              style={{
                width: 20,
                height: 15,
                borderRadius: 3,
                background: "linear-gradient(180deg, #fcd34d, #f59e0b)",
              }}
            />
            <div
              style={{
                position: "absolute",
                bottom: 2,
                width: 6,
                height: 2.5,
                borderRadius: 2,
                background: "#9aa3b8",
              }}
            />
          </div>

          {/* Browser Icon */}
          <div
            style={{
              width: 34,
              height: 34,
              borderRadius: 6,
              background: "rgba(255,255,255,0.06)",
              display: "flex",
              alignItems: "center",
              justifyContent: "center",
              position: "relative",
            }}
          >
            <div
              style={{
                width: 19,
                height: 19,
                borderRadius: "50%",
                background: "linear-gradient(135deg, #38bdf8, #10b981, #2563eb)",
              }}
            />
            <div
              style={{
                position: "absolute",
                bottom: 2,
                width: 6,
                height: 2.5,
                borderRadius: 2,
                background: "#9aa3b8",
              }}
            />
          </div>

          {/* Active Shelf Icon */}
          <div
            style={{
              width: 34,
              height: 34,
              borderRadius: 6,
              background: "rgba(255,255,255,0.11)",
              display: "flex",
              alignItems: "center",
              justifyContent: "center",
              position: "relative",
            }}
          >
            <div
              style={{
                width: 20,
                height: 20,
                borderRadius: 5,
                background: "linear-gradient(180deg, #3b82f6, #2563eb)",
                display: "flex",
                alignItems: "center",
                justifyContent: "center",
              }}
            >
              <svg width={11} height={11} viewBox="0 0 24 24" fill="none" stroke="white" strokeWidth={2.4}>
                <rect x="3.5" y="4.5" width="17" height="15" rx="3.5" />
                <path d="M3.5 13.5h17" />
              </svg>
            </div>
            <div
              style={{
                position: "absolute",
                bottom: 2,
                width: 14,
                height: 2.5,
                borderRadius: 2,
                background: "#60a5fa",
              }}
            />
          </div>
        </div>

        {/* Right System Tray & Windows 11 Clock */}
        <div
          style={{
            display: "flex",
            alignItems: "center",
            justifyContent: "flex-end",
            gap: 12,
            width: 150,
            color: "#e2e8f4",
          }}
        >
          <span style={{ fontSize: 10, opacity: 0.7 }}>^</span>
          {/* Shelf System Tray Icon */}
          <div
            style={{
              width: 16,
              height: 14,
              borderRadius: 3.5,
              border: "1.5px solid #60a5fa",
              display: "flex",
              alignItems: "flex-end",
              justifyContent: "center",
              paddingBottom: 2,
              boxShadow: "0 0 8px rgba(96,165,250,0.45)",
            }}
          >
            <div style={{ width: 8, height: 1.5, background: "#60a5fa" }} />
          </div>
          <div style={{ textAlign: "right", lineHeight: 1.15 }}>
            <div style={{ fontSize: 11, fontWeight: 500 }}>20:12</div>
            <div style={{ fontSize: 10, color: "#9aa3b8" }}>2026/12/06</div>
          </div>
        </div>
      </div>

      {/* Animated Pointer */}
      <Pointer
        x={cursorX}
        y={cursorY}
        ghost={ghost}
        ripple={gridSpring > 0 ? clickRipple : 0}
      />
    </AbsoluteFill>
  );
};
