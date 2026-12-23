// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { AgentStrip } from "../components/AgentStrip";
import { Agents } from "../components/Agents";
import { AppDemo } from "../components/AppDemo";
import { DotField } from "../components/DotField";
import { DownloadButton } from "../components/DownloadButton";
import { Downloads } from "../components/Downloads";
import { Footer } from "../components/Footer";
import { Founder } from "../components/Founder";
import { Gallery } from "../components/Gallery";
import { Header } from "../components/Header";
import { News } from "../components/News";
import { Questions } from "../components/Questions";
import { Reach } from "../components/Reach";
import { Safety } from "../components/Safety";
import { Terminal } from "../components/Terminal";
import { AGENTS } from "../lib/agents";
import { ADDRESS } from "../lib/address";
import { FOUNDER } from "../lib/founder";
import { REPOSITORY, SYSTEMS, changesOf, fileSizes, latestRelease } from "../lib/release";
import css from "./page.module.css";

/** Made again at most once a minute, so a new release shows up by itself. */
export const revalidate = 60;

export default async function Page() {
  const release = await latestRelease();
  const [sizes, changes] = release ? await Promise.all([fileSizes(release), changesOf(release.version)]) : [{}, []];
  const facts = {
    "@context": "https://schema.org",
    "@type": "SoftwareApplication",
    name: "Prowess",
    applicationCategory: "DeveloperApplication",
    operatingSystem: "Windows, macOS, Linux",
    softwareVersion: release?.version,
    license: "https://www.gnu.org/licenses/agpl-3.0.html",
    url: ADDRESS,
    sameAs: REPOSITORY,
    copyrightYear: 2026,
    author: { "@type": "Person", "@id": `${FOUNDER.site}/#person`, name: FOUNDER.name, jobTitle: FOUNDER.work, url: FOUNDER.site, sameAs: FOUNDER.links.map(([, to]) => to) },
    copyrightHolder: { "@id": `${FOUNDER.site}/#person` },
    offers: { "@type": "Offer", price: "0", priceCurrency: "USD" },
  };

  return (
    <>
      <a className="skip" href="#main">Skip to content</a>
      <Header />
      <main id="main">
        <section className={css.hero} aria-labelledby="hero-title">
          <DotField className={css.dots} />
          <div className="wrap">
            <div className={css.words}>
              <h1 id="hero-title">Package manager for AI coding agents</h1>
              <p className="lead">Find, install and update skills, MCP servers and plugins for Claude Code, Codex, Copilot, Cursor and 33 more. Try it right here.</p>
              <div className={css.actions}>
                <DownloadButton />
                <a className="button" href={REPOSITORY}>See the source code</a>
              </div>
              <p className="small">{release ? `Version ${release.version}. ` : ""}Free and open source, for Windows, macOS and Linux.</p>
            </div>
            <AppDemo />
          </div>
        </section>
        <AgentStrip />

        <section id="reach" className={css.first} aria-labelledby="reach-title">
          <div className="wrap">
            <div className="head">
              <h2 id="reach-title">Install once, use it in every agent</h2>
              <p className="lead">Every agent keeps skills and servers in a different place. Choose one, press the agents that should have it, and see what Prowess writes.</p>
            </div>
            <Reach />
          </div>
        </section>

        <section id="inside" className="section" aria-labelledby="inside-title">
          <div className="wrap">
            <div className={`head ${css.middle}`}>
              <h2 id="inside-title">An app that shows everything your agents have</h2>
            </div>
            <Gallery />
          </div>
        </section>

        <section id="safety" className={`section ${css.sky}`} aria-labelledby="safety-title">
          <div className={`wrap ${css.split}`}>
            <div>
              <h2 id="safety-title">A safety check before each install</h2>
              <p className="lead">A skill tells your agent what to do, and a server can do whatever you can. Prowess reads them first and shows you the exact line.</p>
              <ul className={css.points}>
                <li><b>You see the plan.</b> Nothing changes until you agree.</li>
                <li><b>You can go back.</b> Changes to skills and servers can be undone.</li>
                <li><b>Keys stay private.</b> They go into environment variables wherever the agent can read them.</li>
              </ul>
            </div>
            <Safety />
          </div>
        </section>

        <section id="terminal" className="section dark" aria-labelledby="terminal-title">
          <div className="wrap">
            <div className="head">
              <h2 id="terminal-title">The same work from the terminal</h2>
              <p className="lead">The <code>prowess</code> command comes with the app. Commit the project file, and the whole team has the same skills and servers.</p>
            </div>
            <Terminal />
          </div>
        </section>

        <section id="agents" className="section" aria-labelledby="agents-title">
          <div className="wrap">
            <div className="head">
              <h2 id="agents-title">Works with {AGENTS.length} coding agents</h2>
              <p className="lead">Skills work for all but Claude Desktop, and MCP servers for all but Roo Code, DeepSeek Harness and ZCode. You can describe any other agent yourself.</p>
            </div>
            <Agents />
          </div>
        </section>

        {release && changes.length > 0 && <News release={release} changes={changes} />}

        <section id="download" className={`section ${css.sky}`} aria-labelledby="download-title">
          <div className="wrap">
            <div className="head">
              <h2 id="download-title">Download Prowess{release ? ` ${release.version}` : ""}</h2>
              <p className="lead">No account and no usage tracking. The app tells you about new versions and asks before it installs one.</p>
            </div>
            <Downloads sizes={sizes} systems={release ? SYSTEMS.filter((system) => release.files[system]) : SYSTEMS.slice(0, 4)} />
          </div>
        </section>
        <Questions />
        <Founder />
      </main>
      <Footer />
      <script type="application/ld+json" dangerouslySetInnerHTML={{ __html: JSON.stringify(facts).replace(/</g, "\\u003c") }} />
    </>
  );
}
