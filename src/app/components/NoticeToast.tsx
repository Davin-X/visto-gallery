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
  const action = library.noticeAction;
  return (
    <div
      className={`toast ${library.noticeCode ? "toast-warning" : ""}`}
      role={library.noticeCode ? "alert" : "status"}
      aria-live={library.noticeCode ? "assertive" : "polite"}
    >
      <div className="toast-msg">
        <span className="toast-badge" aria-hidden="true">
          {library.noticeCode ? "!" : "✓"}
        </span>
        <p className="toast-text">{library.notice}</p>
        <button
          className="toast-close"
          type="button"
          aria-label="Dismiss notice"
          onClick={() => library.showNotice("")}
        >
          ×
        </button>
      </div>
      {action ? (
        <div className="toast-actions">
          <button
            type="button"
            className="toast-action toast-action-primary"
            onClick={(event) => {
              event.stopPropagation();
              action.run();
              library.showNotice("");
            }}
          >
            {action.label}
          </button>
          {action.alt ? (
            <button
              type="button"
              className="toast-action"
              onClick={(event) => {
                event.stopPropagation();
                action.alt?.run();
                library.showNotice("");
              }}
            >
              {action.alt.label}
            </button>
          ) : null}
        </div>
      ) : null}
    </div>
  );
}
