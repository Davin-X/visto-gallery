/// <reference types="vitest/globals" />
import { afterEach, describe, expect, test, vi } from "vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { AppSidebar, AppTopBar } from "./AppNavigation";

function renderTopBar(overrides: Partial<React.ComponentProps<typeof AppTopBar>> = {}) {
  const onGoBack = vi.fn();
  const onGoForward = vi.fn();
  const props: React.ComponentProps<typeof AppTopBar> = {
    screen: "Library",
    activeAlbumName: null,
    busy: false,
    progressPhase: null,
    sidebarOpen: true,
    showInspector: false,
    inspectorAvailable: true,
    onToggleSidebar: vi.fn(),
    onToggleInspector: vi.fn(),
    onToggleAppearance: vi.fn(),
    onCycleAccent: vi.fn(),
    appearance: "light",
    onOpenSettings: vi.fn(),
    canGoBack: false,
    canGoForward: false,
    onGoBack,
    onGoForward,
    onMouseDown: vi.fn(),
    onDoubleClick: vi.fn(),
    ...overrides,
  };
  render(<AppTopBar {...props} />);
  return { onGoBack, onGoForward };
}

afterEach(cleanup);

describe("AppTopBar history controls", () => {
  test("keeps both controls visible but disabled when there is no history", () => {
    renderTopBar();

    expect(screen.getByRole("button", { name: "Go back" })).toBeDisabled();
    expect(screen.getByRole("button", { name: "Go forward" })).toBeDisabled();
  });

  test("leaves Back to the viewer's own arrow, but keeps the sidebar button", () => {
    renderTopBar({ screen: "Viewer", canGoBack: true });

    expect(screen.queryByRole("button", { name: "Go back" })).toBeNull();
    expect(screen.getByRole("button", { name: "Hide sidebar" })).toBeEnabled();
  });

  test("keeps the accent color one click away", () => {
    const onCycleAccent = vi.fn();
    renderTopBar({ onCycleAccent });

    fireEvent.click(screen.getByRole("button", { name: "Accent color" }));

    expect(onCycleAccent).toHaveBeenCalledOnce();
  });

  test("has no window button without a handler, as on macOS", () => {
    renderTopBar({});

    expect(screen.queryByRole("button", { name: "Maximize/restore window" })).toBeNull();
  });

  test("toggles maximize from the top bar", () => {
    const onToggleMaximize = vi.fn();
    renderTopBar({ onToggleMaximize });

    fireEvent.click(screen.getByRole("button", { name: "Maximize/restore window" }));

    expect(onToggleMaximize).toHaveBeenCalledOnce();
  });

  test("enabled controls walk the navigation history", () => {
    const { onGoBack, onGoForward } = renderTopBar({
      canGoBack: true,
      canGoForward: true,
    });

    fireEvent.click(screen.getByRole("button", { name: "Go back" }));
    fireEvent.click(screen.getByRole("button", { name: "Go forward" }));

    expect(onGoBack).toHaveBeenCalledTimes(1);
    expect(onGoForward).toHaveBeenCalledTimes(1);
  });

  test("the video player keeps its own back arrow", () => {
    renderTopBar({ screen: "Video", canGoBack: true, canGoForward: true });

    expect(screen.queryByRole("button", { name: "Go back" })).toBeNull();
    expect(screen.queryByRole("button", { name: "Go forward" })).toBeNull();
  });

  test("names Duplicates by its Clean up destination", () => {
    renderTopBar({ screen: "Duplicates" });
    expect(screen.getByText("Clean up")).toBeInTheDocument();
  });
});

const zeroStats = {
  photos: 0,
  videos: 0,
  raws: 0,
  animations: 0,
  animationsSize: 0,
  uncategorized: 0,
  favorites: 0,
  hidden: 0,
  photoSize: 0,
  videoSize: 0,
  rawSize: 0,
  uncategorizedSize: 0,
  favoriteSize: 0,
  hiddenSize: 0,
  totalSize: 0,
};

function renderSidebar(overrides: Partial<React.ComponentProps<typeof AppSidebar>> = {}) {
  const onOpenScreen = vi.fn();
  render(
    <AppSidebar
      screen="Library"
      folders={[]}
      sourcesSheetOpen={false}
      stats={zeroStats}
      updateAvailable={false}
      updateVersion={null}
      appVersion="0.5.0"
      sidebarCollapsed={false}
      onToggleCollapse={vi.fn()}
      onOpenScreen={onOpenScreen}
      onOpenSources={vi.fn()}
      onOpenUpdate={vi.fn()}
      {...overrides}
    />,
  );
  return { onOpenScreen };
}

describe("Clean up sidebar entry", () => {
  test("does not crash while a partial stats response is loading", () => {
    // Old catalogs and the browser harness can briefly omit newly added
    // counters. Rendering navigation must remain safe so the app can recover.
    const partialStats = {
      photos: 2,
    } as unknown as React.ComponentProps<typeof AppSidebar>["stats"];

    expect(() => renderSidebar({ stats: partialStats })).not.toThrow();
    fireEvent.click(screen.getByRole("button", { name: /Library stats/ }));
    expect(screen.getByText("Photos")).toBeInTheDocument();
  });

  test("opens Duplicates and stays highlighted there", () => {
    const { onOpenScreen } = renderSidebar({ screen: "Duplicates" });
    const entry = screen.getByRole("button", { name: "Clean up" });

    expect(entry).toHaveAttribute("aria-current", "page");
    expect(screen.queryByRole("button", { name: "Duplicates" })).toBeNull();
    fireEvent.click(entry);
    expect(onOpenScreen).toHaveBeenCalledWith("Duplicates");
  });
});

test("marks the sidebar button when an update waits behind a hidden sidebar", () => {
  renderTopBar({ sidebarOpen: false, updateAvailable: true });
  expect(screen.getByRole("button", { name: "Show sidebar, update available" })).toBeTruthy();
});
