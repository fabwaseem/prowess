import { Cancel01Icon, MinusSignIcon, Search01Icon, SquareIcon } from "@hugeicons/core-free-icons";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Icon } from "./Icon";

const MAC = navigator.userAgent.includes("Mac OS");

/** The Mac draws its own window buttons. */
export function TitleBar({ busy, search }: { busy?: string; search: () => void }) {
  return (
    <div className="titlebar" data-tauri-drag-region>
      <button className="jump" onClick={search}>
        <Icon of={Search01Icon} size={15} />
        Go to a skill or page
        <kbd>{MAC ? "⌘K" : "Ctrl K"}</kbd>
      </button>
      {!MAC && (
        <div className="window-buttons">
          <button aria-label="Minimize" onClick={() => void getCurrentWindow().minimize()}>
            <Icon of={MinusSignIcon} size={15} />
          </button>
          <button aria-label="Maximize" onClick={() => void getCurrentWindow().toggleMaximize()}>
            <Icon of={SquareIcon} size={12} />
          </button>
          <button className="leave" aria-label="Close window" onClick={() => void getCurrentWindow().close()}>
            <Icon of={Cancel01Icon} size={16} />
          </button>
        </div>
      )}
      {busy && <div className="progress" />}
    </div>
  );
}
