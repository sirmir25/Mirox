const repoUrl = "https://github.com/sirmir25/Mirox";

const milestones = [
  { id: "B1", title: "UEFI boot", detail: "Bootloader, ELF loading, and the Mirox boot protocol.", state: "done" },
  { id: "B2", title: "Memory + CPU", detail: "Frame allocator, kernel heap, GDT, and IDT.", state: "done" },
  { id: "B3", title: "Syscall gate", detail: "The first stable Mirox syscalls and error model.", state: "next" },
  { id: "B4", title: "Processes", detail: "Tasks, scheduling, address spaces, and lifecycle.", state: "planned" },
  { id: "B5", title: "VFS + sysctl", detail: "A unified descriptor model and typed configuration tree.", state: "planned" },
  { id: "B6", title: "Drivers", detail: "A unified device model and first user-space server.", state: "planned" },
];

const principles = [
  { source: "Unix", title: "One object model", text: "Files, devices, pipes, and sockets share one descriptor namespace—small tools, simple composition." },
  { source: "BSD", title: "Stable by design", text: "Append-only syscall numbers, a typed sysctl tree, and capability-oriented security as a first-class primitive." },
  { source: "Linux", title: "Pragmatic hardware", text: "One driver model with hotplug and a unified bus abstraction, without inheriting Linux’s userspace ABI." },
];

function Arrow() {
  return (
    <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 12h14m-5-5 5 5-5 5" /></svg>
  );
}

function CopyMark() {
  return (
    <svg viewBox="0 0 24 24" aria-hidden="true"><rect x="8" y="8" width="11" height="11" rx="1" /><path d="M16 8V5H5v11h3" /></svg>
  );
}

export default function Home() {
  return (
    <main>
      <div className="noise" aria-hidden="true" />
      <nav className="nav">
        <a className="wordmark" href="#top" aria-label="Mirox home">
          <span className="mark">M</span><b>Mirox</b><small>kernel</small>
        </a>
        <div className="nav-links">
          <a href="#architecture">Architecture</a>
          <a href="#roadmap">Roadmap</a>
          <a href="#build">Build</a>
        </div>
        <a className="github-link" href={repoUrl}>GitHub <Arrow /></a>
      </nav>

      <section className="hero" id="top">
        <div className="hero-grid" aria-hidden="true" />
        <div className="hero-copy">
          <p className="eyebrow"><span>●</span> Milestone B2 complete · x86-64</p>
          <h1>A small kernel<br />with <em>big opinions.</em></h1>
          <p className="lede">
            Mirox is a from-scratch operating system kernel written in Rust. It
            boots through UEFI, owns its entire stack, and borrows ideas—not code.
          </p>
          <div className="hero-actions">
            <a className="button primary" href="#build">Build Mirox <Arrow /></a>
            <a className="button secondary" href={`${repoUrl}/blob/main/DESIGN.md`}>Read the design charter</a>
          </div>
        </div>

        <div className="kernel-visual" aria-label="Mirox kernel architecture diagram">
          <div className="scope scope-a" />
          <div className="scope scope-b" />
          <div className="core"><span>MX</span><b>kernel</b><small>x86_64</small></div>
          <div className="satellite sat-boot"><i />UEFI boot</div>
          <div className="satellite sat-mm"><i />memory</div>
          <div className="satellite sat-cpu"><i />CPU tables</div>
          <div className="coordinate coord-a">0x4D49524F585F424F</div>
          <div className="coordinate coord-b">ring 0 / long mode</div>
        </div>
      </section>

      <section className="status-strip" aria-label="Current Mirox status">
        <div><span>Current</span><b>0.1 / pre-alpha</b></div>
        <div><span>Boot</span><b>UEFI x86-64</b></div>
        <div><span>Language</span><b>Rust nightly</b></div>
        <div><span>License</span><b>Source available</b></div>
      </section>

      <section className="manifesto" id="architecture">
        <p className="section-label">01 / Architecture</p>
        <h2>Not Linux-compatible.<br />Not POSIX-bound.<br /><em>Not nostalgic.</em></h2>
        <div className="manifesto-copy">
          <p>
            Mirox is a hybrid kernel: a lean monolithic core for hot paths, with
            room for non-critical drivers and services to live in isolated user space.
          </p>
          <p>
            The system keeps what still works—descriptors, stable syscalls,
            composable tools—and rejects historical contracts that no longer earn
            their complexity.
          </p>
        </div>
      </section>

      <section className="traditions">
        <div className="section-head">
          <div><p className="section-label">02 / Influences</p><h2>Three traditions.<br />One system.</h2></div>
          <p>Mirox chooses a clear answer for each subsystem instead of copying a complete operating system wholesale.</p>
        </div>
        <div className="principle-grid">
          {principles.map((item, index) => (
            <article key={item.source}>
              <div className="principle-top"><span>0{index + 1}</span><b>{item.source}</b></div>
              <h3>{item.title}</h3>
              <p>{item.text}</p>
            </article>
          ))}
        </div>
      </section>

      <section className="inside">
        <div className="inside-copy">
          <p className="section-label">03 / Inside the kernel</p>
          <h2>Every layer<br />is ours to own.</h2>
          <p>
            The bootloader speaks a tiny shared protocol, hands the physical
            memory map to the kernel, and gets out of the way. From there Mirox
            initializes segmentation, interrupts, allocation, and the heap.
          </p>
          <a href={`${repoUrl}/tree/main/kernel/src`}>Explore kernel source <Arrow /></a>
        </div>
        <div className="boot-console">
          <div className="console-bar"><i /><i /><i /><span>serial0 — 115200</span></div>
          <pre><code><span>MIROX/UEFI</span> loading kernel.elf{`\n`}<b>ok</b>  ELF64 entry 0xffffffff80000000{`\n`}<b>ok</b>  boot protocol MIROX_BO{`\n`}<b>ok</b>  GDT installed{`\n`}<b>ok</b>  IDT installed{`\n`}<b>ok</b>  frame allocator online{`\n`}<b>ok</b>  kernel heap online{`\n\n`}<em>mirox&gt;_</em></code></pre>
        </div>
      </section>

      <section className="roadmap" id="roadmap">
        <div className="section-head">
          <div><p className="section-label">04 / Roadmap</p><h2>Built in honest<br />increments.</h2></div>
          <p>The roadmap moves from hardware ownership to processes, files, and isolated services. No fake version-one finish line.</p>
        </div>
        <div className="milestones">
          {milestones.map((item) => (
            <article className={item.state} key={item.id}>
              <div className="milestone-id"><span>{item.id}</span><i /></div>
              <div><h3>{item.title}</h3><p>{item.detail}</p></div>
              <b>{item.state === "done" ? "complete" : item.state}</b>
            </article>
          ))}
        </div>
      </section>

      <section className="build" id="build">
        <div className="build-intro">
          <p className="section-label">05 / Build & run</p>
          <h2>Your host.<br />Our kernel.</h2>
          <p>
            Produce the same 64 MiB UEFI image from Linux or Windows, then boot it
            in QEMU. Rust nightly and the target configuration stay pinned in the repository.
          </p>
        </div>
        <div className="platforms">
          <article>
            <header><div className="platform-icon linux">Lx</div><div><b>Linux</b><span>bash · QEMU · OVMF · mtools</span></div></header>
            <pre><code><span>$</span> sudo apt install qemu-system-x86 ovmf mtools{`\n`}<span>$</span> rustup toolchain install nightly --component rust-src --target x86_64-unknown-uefi{`\n`}<span>$</span> bash build/make-image.sh{`\n`}<span>$</span> bash build/qemu-run.sh</code></pre>
            <a href={`${repoUrl}#linux`}>Linux details <Arrow /></a>
          </article>
          <article>
            <header><div className="platform-icon windows">⊞</div><div><b>Windows</b><span>PowerShell · QEMU · OVMF · mtools</span></div></header>
            <pre><code><span>PS&gt;</span> rustup toolchain install nightly --component rust-src --target x86_64-unknown-uefi{`\n`}<span>PS&gt;</span> powershell -ExecutionPolicy Bypass -File build\make-image.ps1{`\n`}<span>PS&gt;</span> powershell -ExecutionPolicy Bypass -File build\qemu-run.ps1</code></pre>
            <a href={`${repoUrl}#windows`}>Windows details <Arrow /></a>
          </article>
        </div>
        <div className="build-note"><CopyMark /><p><b>Prefer WSL2?</b> Use the Linux flow unchanged inside WSL. Set <code>MIROX_OVMF</code> when firmware lives outside a standard path.</p></div>
      </section>

      <section className="cta">
        <div className="cta-mark">M</div>
        <p className="section-label">The next instruction is yours.</p>
        <h2>Boot something<br />you understand.</h2>
        <a className="button light" href={repoUrl}>View Mirox on GitHub <Arrow /></a>
      </section>

      <footer>
        <a className="wordmark" href="#top"><span className="mark">M</span><b>Mirox</b></a>
        <p>From-scratch x86-64 operating system kernel.</p>
        <p>Rust · UEFI · no inherited kernel code</p>
      </footer>
    </main>
  );
}
