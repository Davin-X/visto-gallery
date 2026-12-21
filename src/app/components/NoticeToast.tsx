import { useShallow } from "zustand/react/shallow";
import { useLibraryStore } from "../../engine/stores";

/** The transient notice toast; clicking it (or its action) dismisses it. */
export function NoticeToast() {
  const library = useLibraryStore(
    useShallow((s) => ({
      notice: s.notice,
      noticeCode: s.noticeCode,
      noticeAction: s.noticeAction,
      showNotice: s.showNotice,
    })),
  );
  if (!library.notice) return null;
  return (
    <div
      className={`toast ${library.noticeCode ? "toast-warning" : ""} ${library.noticeAction ? "toast-has-actions" : ""}`}
      role={library.noticeCode ? "alert" : "status"}
      aria-live={library.noticeCode ? "assertive" : "polite"}
    >
      <div className="toast-msg">
        <span aria-hidden="true">{library.noticeCode ? "!" : "✓"}</span>
        {library.notice}
      </div>
      {library.noticeAction ? (
        <button
          type="button"
          className="toast-action toast-action-primary"
          onClick={(event) => {
            event.stopPropagation();
            library.noticeAction?.run();
            library.showNotice("");
          }}
        >
          {library.noticeAction.label}
        </button>
      ) : null}
      {library.noticeAction?.alt ? (
        <button
          type="button"
          className="toast-action"
          onClick={(event) => {
            event.stopPropagation();
            library.noticeAction?.alt?.run();
            library.showNotice("");
          }}
        >
          {library.noticeAction.alt.label}
        </button>
      ) : null}
      <button
        className="toast-action"
        type="button"
        aria-label="Dismiss notice"
        onClick={() => library.showNotice("")}
      >
        ×
      </button>
    </div>
  );
}
