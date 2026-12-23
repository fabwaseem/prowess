import { useSyncExternalStore } from "react";

const QUERY = "(prefers-reduced-motion: reduce)";
const listen = (changed: () => void) => {
  const query = matchMedia(QUERY);
  query.addEventListener("change", changed);
  return () => query.removeEventListener("change", changed);
};

/** Whether someone asked for less motion. The server does not know, and says no. */
export const useCalm = () => useSyncExternalStore(listen, () => matchMedia(QUERY).matches, () => false);
