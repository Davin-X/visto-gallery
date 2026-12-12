import { type CSSProperties, type ReactNode, useEffect, useRef } from "react";
import { PanelResizer } from "../../design/components/PanelResizer";
import { useInspectorWidth, useSettingsStore } from "../../engine/stores";

interface InspectorLayoutProps {
  /** The inspector panel, or null while it is closed. */
  inspector: ReactNode;
  children: ReactNode;
}

/** A screen with the resizable inspector on its right. */
export function InspectorLayout({ inspector, children }: InspectorLayoutProps) {
  const open = Boolean(inspector);
  const updateSettings = useSettingsStore((s) => s.update);
  const inspectorWidth = useInspectorWidth();
  const layoutRef = useRef<HTMLDivElement>(null);
  const maxWidth = () =>
    Math.min(480, Math.max(240, (layoutRef.current?.clientWidth ?? window.innerWidth) - 360));
  // A width persisted on a large display must not squeeze the main pane below
  // a usable size when the window is later made narrower. The drag handle uses
  // the same bound; this keeps the resting layout honest after a window resize.
  useEffect(() => {
    if (!open) return;
    const clampWidth = () => {
      if (!layoutRef.current) return;
      const max = maxWidth();
      if (inspectorWidth > max) void updateSettings("inspectorWidth", max);
    };
    clampWidth();
    window.addEventListener("resize", clampWidth);
    return () => window.removeEventListener("resize", clampWidth);
  }, [inspectorWidth, open, updateSettings]);

  return (
    <div
      ref={layoutRef}
      className={`library-layout ${open ? "with-inspector" : ""}`}
      style={{ "--inspector-width": `${inspectorWidth}px` } as CSSProperties}
    >
      {children}
      {open && (
        <PanelResizer
          side="right"
          width={inspectorWidth}
          min={240}
          max={maxWidth}
          cssVar="--inspector-width"
          targetRef={layoutRef}
          onCommit={(next) => void updateSettings("inspectorWidth", next)}
          defaultWidth={300}
          label="Resize inspector"
        />
      )}
      {inspector}
    </div>
  );
}
