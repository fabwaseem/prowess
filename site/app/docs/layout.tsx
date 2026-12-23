// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import type { ReactNode } from "react";
import { DocsNav } from "../../components/DocsNav";
import { Footer } from "../../components/Footer";
import { Header } from "../../components/Header";
import css from "./docs.module.css";

export default function DocsLayout({ children }: { children: ReactNode }) {
  return (
    <>
      <a className="skip" href="#main">Skip to the text</a>
      <Header />
      <div className={`wrap ${css.docs}`}>
        <DocsNav />
        <main id="main">{children}</main>
      </div>
      <Footer />
    </>
  );
}
