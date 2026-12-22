import { ComputerIcon, Moon02Icon, Sun03Icon } from "@hugeicons/core-free-icons";
import { useState } from "react";
import { Icon } from "../parts/Icon";
import { applyTheme, savedTheme, type Theme } from "../theme";

const THEMES = [
  { id: "system", name: "Like the system", icon: ComputerIcon },
  { id: "light", name: "Light", icon: Sun03Icon },
  { id: "dark", name: "Dark", icon: Moon02Icon },
] as const;

export function Settings() {
  const [theme, setTheme] = useState<Theme>(savedTheme);
  return (
    <div className="page">
      <div className="page-head">
        <h1>Settings</h1>
      </div>
      <fieldset className="themes">
        <legend>Appearance</legend>
        {THEMES.map(({ id, name, icon }) => (
          <label key={id}>
            <input
              type="radio"
              name="theme"
              checked={theme === id}
              onChange={() => {
                setTheme(id);
                applyTheme(id);
              }}
            />
            <span className={`theme-picture ${id}`} aria-hidden="true">
              <i />
              <i />
              <i />
            </span>
            <span className="theme-name">
              <Icon of={icon} />
              {name}
            </span>
          </label>
        ))}
      </fieldset>
      <section className="promises">
        <h2>What Prowess does with your files</h2>
        <ul>
          <li>It changes nothing before you have confirmed the list of changes.</li>
          <li>It never runs anything a skill contains.</li>
          <li>It goes online only when you add a source, open one, install, or look for updates.</li>
        </ul>
      </section>
    </div>
  );
}
