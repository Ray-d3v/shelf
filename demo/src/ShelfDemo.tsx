import React from "react";
import {
  AbsoluteFill,
  OffthreadVideo,
  interpolate,
  spring,
  staticFile,
  useCurrentFrame,
  useVideoConfig,
} from "remotion";

const FONT =
  '"Segoe UI Variable", "Segoe UI", -apple-system, BlinkMacSystemFont, system-ui, sans-serif';

interface Step {
  start: number;
  end: number;
  title: string;
  desc: string;
}

const STEPS: Step[] = [
  {
    start: 0,
    end: 68,
    title: "Layered Stacks & Real Thumbnails",
    desc: "Async PNG previews and inline expandable file stacks.",
  },
  {
    start: 68,
    end: 125,
    title: "Visual Grid & List Views",
    desc: "One-click switch between tactile list and 2-column grid.",
  },
  {
    start: 125,
    end: 178,
    title: "Instant Light & Dark Themes",
    desc: "OKLab surfaces, frosted floating dock, smooth springs.",
  },
  {
    start: 178,
    end: 216,
    title: "Ultra-Lightweight Native Rust",
    desc: "Built with Rune. 0 frames drawn at rest. Alt+Shift+Y.",
  },
];

export const ShelfDemo: React.FC = () => {
  const frame = useCurrentFrame();
  const { fps, durationInFrames } = useVideoConfig();

  const intro = spring({
    frame,
    fps,
    config: { damping: 18, stiffness: 120 },
  });

  const videoEnter = spring({
    frame: Math.max(0, frame - 4),
    fps,
    config: { damping: 16, stiffness: 130 },
  });

  const progress = interpolate(frame, [0, durationInFrames - 1], [0, 100], {
    extrapolateLeft: "clamp",
    extrapolateRight: "clamp",
  });

  const pulse = 0.65 + 0.35 * Math.sin((frame / fps) * Math.PI * 2.5);

  return (
    <AbsoluteFill
      style={{
        fontFamily: FONT,
        background:
          "radial-gradient(circle at 74% 46%, rgba(59, 130, 246, 0.24), transparent 52%), radial-gradient(circle at 18% 82%, rgba(99, 102, 241, 0.16), transparent 48%), linear-gradient(155deg, #0b0e15 0%, #111623 55%, #0a0d14 100%)",
        display: "flex",
        flexDirection: "row",
        alignItems: "center",
        padding: "36px 44px",
        gap: 40,
        boxSizing: "border-box",
      }}
    >
      {/* Left Column: Kinetic Product Narrative synced to real footage */}
      <div
        style={{
          flex: 1,
          height: "100%",
          display: "flex",
          flexDirection: "column",
          justifyContent: "space-between",
          opacity: intro,
          transform: `translateY(${(1 - intro) * 14}px)`,
        }}
      >
        {/* Top Badge + Title */}
        <div>
          <div
            style={{
              display: "inline-flex",
              alignItems: "center",
              gap: 8,
              padding: "5px 12px",
              borderRadius: 999,
              background: "rgba(255,255,255,0.06)",
              border: "1px solid rgba(255,255,255,0.10)",
              marginBottom: 18,
            }}
          >
            <span
              style={{
                width: 7,
                height: 7,
                borderRadius: "50%",
                background: "#34d399",
                boxShadow: "0 0 8px rgba(52, 211, 153, 0.9)",
                opacity: pulse,
              }}
            />
            <span
              style={{
                fontSize: 11,
                fontWeight: 600,
                letterSpacing: "0.06em",
                color: "rgba(226, 232, 244, 0.88)",
              }}
            >
              REAL CAPTURE · WINDOWS 11 · RUNE
            </span>
          </div>

          <div
            style={{
              display: "flex",
              alignItems: "center",
              gap: 12,
              marginBottom: 10,
            }}
          >
            <div
              style={{
                width: 38,
                height: 38,
                borderRadius: 11,
                background: "linear-gradient(180deg, #3b82f6, #2563eb)",
                border: "1px solid rgba(255,255,255,0.28)",
                boxShadow: "0 6px 20px rgba(37, 99, 235, 0.45)",
                display: "flex",
                alignItems: "center",
                justifyContent: "center",
              }}
            >
              <svg
                width={20}
                height={20}
                viewBox="0 0 24 24"
                fill="none"
                stroke="white"
                strokeWidth={2}
              >
                <rect x="3.5" y="4.5" width="17" height="15" rx="3.5" />
                <path d="M3.5 13.5h17M9.5 16.5h5" strokeLinecap="round" />
              </svg>
            </div>
            <h1
              style={{
                margin: 0,
                fontSize: 38,
                fontWeight: 750,
                letterSpacing: "-0.03em",
                color: "#f8fafc",
              }}
            >
              Shelf
            </h1>
          </div>

          <p
            style={{
              margin: 0,
              fontSize: 15,
              lineHeight: 1.45,
              color: "#9aa5bc",
            }}
          >
            Floating file & snippet holder built in pure Rust.
            <br />
            Zero Electron. Native GPU rendering.
          </p>
        </div>

        {/* Synced Feature Timeline */}
        <div style={{ display: "flex", flexDirection: "column", gap: 10 }}>
          {STEPS.map((step, i) => {
            const active = frame >= step.start && frame < step.end;
            const stepProg = active
              ? spring({
                  frame: frame - step.start,
                  fps,
                  config: { damping: 18, stiffness: 180 },
                })
              : 0;
            return (
              <div
                key={step.title}
                style={{
                  position: "relative",
                  padding: "11px 14px 11px 18px",
                  borderRadius: 13,
                  background: active
                    ? "rgba(59, 130, 246, 0.13)"
                    : "rgba(255, 255, 255, 0.025)",
                  border: active
                    ? "1px solid rgba(96, 165, 250, 0.38)"
                    : "1px solid rgba(255, 255, 255, 0.05)",
                  opacity: active ? 1 : 0.48,
                  transform: `translateX(${active ? stepProg * 4 : 0}px)`,
                }}
              >
                {active && (
                  <div
                    style={{
                      position: "absolute",
                      left: 5,
                      top: 10,
                      bottom: 10,
                      width: 3,
                      borderRadius: 2,
                      background: "#60a5fa",
                      boxShadow: "0 0 8px rgba(96, 165, 250, 0.85)",
                    }}
                  />
                )}
                <div
                  style={{
                    fontSize: 13.5,
                    fontWeight: 650,
                    color: active ? "#f1f5f9" : "#cbd5e1",
                  }}
                >
                  {i + 1}. {step.title}
                </div>
                <div
                  style={{
                    fontSize: 11.5,
                    color: active ? "#b6c2d9" : "#7d889e",
                    marginTop: 2,
                  }}
                >
                  {step.desc}
                </div>
              </div>
            );
          })}
        </div>

        {/* Bottom Progress & Repo Tag */}
        <div>
          <div
            style={{
              height: 3,
              width: "100%",
              borderRadius: 2,
              background: "rgba(255,255,255,0.08)",
              overflow: "hidden",
              marginBottom: 8,
            }}
          >
            <div
              style={{
                height: "100%",
                width: `${progress}%`,
                background: "linear-gradient(90deg, #3b82f6, #60a5fa)",
                borderRadius: 2,
              }}
            />
          </div>
          <div
            style={{
              display: "flex",
              justifyContent: "space-between",
              fontSize: 11,
              color: "#6b768e",
              fontWeight: 500,
            }}
          >
            <span>github.com/Ray-d3v/shelf</span>
            <span>Live screen capture</span>
          </div>
        </div>
      </div>

      {/* Right Column: REAL Live Screen Recording of shelf.exe on Windows 11 */}
      <div
        style={{
          width: 406,
          height: 568,
          flexShrink: 0,
          borderRadius: 20,
          overflow: "hidden",
          position: "relative",
          border: "1px solid rgba(255,255,255,0.14)",
          boxShadow:
            "0 30px 70px rgba(0, 0, 0, 0.65), 0 0 40px rgba(59, 130, 246, 0.14)",
          transform: `scale(${interpolate(videoEnter, [0, 1], [0.95, 1])})`,
          opacity: videoEnter,
          background: "#12151e",
        }}
      >
        <OffthreadVideo
          src={staticFile("shelf-live.mp4")}
          style={{
            width: "100%",
            height: "100%",
            objectFit: "cover",
          }}
        />
      </div>
    </AbsoluteFill>
  );
};
