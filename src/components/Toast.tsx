import type { Toast } from "../hooks/useAppState";
import { AlertIcon, CheckIcon, CloseIcon, FilmIcon } from "./Icons";

interface ToastStackProps {
  toasts: Toast[];
  onDismiss: (id: number) => void;
}

function ToastIcon({ kind }: { kind: Toast["kind"] }) {
  if (kind === "success") return <CheckIcon size={15} />;
  if (kind === "error") return <AlertIcon size={15} />;
  return <FilmIcon size={15} />;
}

export default function ToastStack({ toasts, onDismiss }: ToastStackProps) {
  return (
    <div className="toast-stack" role="region" aria-label="Notifications">
      {toasts.map((toast) => (
        <div
          key={toast.id}
          className={`toast toast-${toast.kind}`}
          role={toast.kind === "error" ? "alert" : "status"}
        >
          <span className="toast-icon" aria-hidden="true">
            <ToastIcon kind={toast.kind} />
          </span>
          <div className="toast-copy">
            <strong>{toast.title}</strong>
            {toast.detail && <span>{toast.detail}</span>}
          </div>
          <button
            type="button"
            className="toast-close"
            onClick={() => onDismiss(toast.id)}
            aria-label="Dismiss notification"
          >
            <CloseIcon size={14} />
          </button>
        </div>
      ))}
    </div>
  );
}
