(() => {
  const OWNER_REPO = "Trinankur002/AnyVert";
  const RELEASE_API = `https://api.github.com/repos/${OWNER_REPO}/releases/latest`;
  const FALLBACK_URL = `https://github.com/${OWNER_REPO}/releases/latest`;

  const htmlEl = document.documentElement;
  const themeSelect = document.getElementById("theme-select");
  const modeToggle = document.getElementById("mode-toggle");

  function applyTheme(theme, mode) {
    htmlEl.setAttribute("data-theme", theme);
    htmlEl.setAttribute("data-mode", mode);
    themeSelect.value = theme;
    modeToggle.textContent = mode === "dark" ? "Dark" : "Light";
  }

  themeSelect.addEventListener("change", () => {
    applyTheme(themeSelect.value, htmlEl.getAttribute("data-mode") || "dark");
  });

  modeToggle.addEventListener("click", () => {
    const next = htmlEl.getAttribute("data-mode") === "dark" ? "light" : "dark";
    applyTheme(themeSelect.value, next);
  });

  // Hero screenshot tab switcher
  const heroImg = document.getElementById("hero-screenshot");
  document.querySelectorAll(".showcase-tabs .tab-btn[data-shot]").forEach((btn) => {
    btn.addEventListener("click", () => {
      document.querySelectorAll(".showcase-tabs .tab-btn[data-shot]").forEach((b) => b.classList.remove("active"));
      btn.classList.add("active");
      heroImg.src = btn.getAttribute("data-shot");
      heroImg.alt = btn.getAttribute("data-alt") || "AnyVert Desktop Screenshot";
    });
  });

  // Interactive 5-theme cards
  document.querySelectorAll(".theme-gallery-card").forEach((card) => {
    const activate = () => {
      applyTheme(card.dataset.pickTheme, card.dataset.pickMode);
    };
    card.addEventListener("click", activate);
    card.addEventListener("keydown", (e) => {
      if (e.key === "Enter" || e.key === " ") {
        e.preventDefault();
        activate();
      }
    });
  });

  // Format explorer loaded from ./data/format_matrix.json
  const grid = document.getElementById("formats-grid");
  const searchInput = document.getElementById("format-search");
  const summaryEl = document.getElementById("matrix-summary");
  let allFormats = [];
  let activeCat = "All";

  function renderFormats() {
    const q = searchInput.value.trim().toLowerCase();
    const list = allFormats.filter((f) => {
      if (activeCat !== "All" && f.category !== activeCat) return false;
      if (!q) return true;
      const hay = `${f.display_name} ${f.extension} ${f.category} ${f.domain} ${(f.active_convert_outputs || []).join(" ")}`.toLowerCase();
      return hay.includes(q);
    });

    grid.innerHTML = "";
    if (list.length === 0) {
      grid.innerHTML = '<div class="card fmt-card"><span class="fmt-cat">No formats matched that filter.</span></div>';
      return;
    }

    const frag = document.createDocumentFragment();
    for (const f of list) {
      const card = document.createElement("article");
      card.className = "card fmt-card";

      const head = document.createElement("div");
      head.className = "fmt-head";
      const name = document.createElement("span");
      name.className = "fmt-name";
      name.textContent = f.display_name;
      const ext = document.createElement("span");
      ext.className = "fmt-ext";
      ext.textContent = `.${f.extension}`;
      head.append(name, ext);

      const cat = document.createElement("div");
      cat.className = "fmt-cat";
      cat.textContent = `${f.category} · ${f.domain}`;

      const targets = document.createElement("div");
      targets.className = "fmt-targets";
      const outs = f.active_convert_outputs || [];
      if (outs.length === 0) {
        const chip = document.createElement("span");
        chip.className = "chip";
        chip.textContent = f.capabilities && f.capabilities.can_inspect ? "Inspect / Extract" : "Read-only";
        targets.appendChild(chip);
      } else {
        for (const t of outs.slice(0, 7)) {
          const chip = document.createElement("span");
          chip.className = "chip";
          chip.textContent = `→ ${t}`;
          targets.appendChild(chip);
        }
        if (outs.length > 7) {
          const more = document.createElement("span");
          more.className = "chip";
          more.textContent = `+${outs.length - 7} more`;
          targets.appendChild(more);
        }
      }

      card.append(head, cat, targets);
      frag.appendChild(card);
    }
    grid.appendChild(frag);
  }

  document.querySelectorAll("#cat-filters .tab-btn").forEach((btn) => {
    btn.addEventListener("click", () => {
      document.querySelectorAll("#cat-filters .tab-btn").forEach((b) => b.classList.remove("active"));
      btn.classList.add("active");
      activeCat = btn.dataset.cat;
      renderFormats();
    });
  });

  searchInput.addEventListener("input", renderFormats);

  fetch("./data/format_matrix.json")
    .then((r) => (r.ok ? r.json() : Promise.reject(new Error("matrix load failed"))))
    .then((data) => {
      allFormats = data.formats || [];
      if (summaryEl && data.total_formats && data.total_convert_edges) {
        summaryEl.textContent = `${data.total_formats} formats · ${data.total_convert_edges} directed conversion paths across ${(data.engines || []).length} pure-Rust engines.`;
      }
      renderFormats();
    })
    .catch(() => {
      summaryEl.textContent = "Serve website over HTTP or GitHub Pages to browse all 96 formats interactively.";
    });

  // Live GitHub Releases API download picker with cached fallback
  function fmtMiB(bytes) {
    return `${(bytes / (1024 * 1024)).toFixed(2)} MiB`;
  }

  function applyReleaseData(rel) {
    if (!rel || !Array.isArray(rel.assets)) return;
    const tag = rel.tag_name || "v1.0.0";
    const statusEl = document.getElementById("release-status");
    const published = rel.published_at ? new Date(rel.published_at).toLocaleDateString() : "";
    statusEl.textContent = `Latest GitHub Release: ${tag}${published ? ` · Published ${published}` : ""}`;

    document.querySelectorAll('[data-role="ver-badge"]').forEach((b, i) => {
      b.textContent = i === 0 ? tag : `${tag} · Recommended`;
    });

    const portable = rel.assets.find((a) => /Portable-win64\.zip$/i.test(a.name));
    const setup = rel.assets.find((a) => /Setup-win64\.zip$/i.test(a.name));
    const cli = rel.assets.find((a) => /CLI-.*-win64\.exe$/i.test(a.name));
    const sums = rel.assets.find((a) => /SHA256SUMS\.txt$/i.test(a.name));

    const heroBtn = document.getElementById("hero-primary-dl");
    if (setup) {
      document.getElementById("dl-setup-btn").href = setup.browser_download_url;
      document.getElementById("dl-setup-meta").textContent = `${setup.name} (${fmtMiB(setup.size)})`;
      heroBtn.href = setup.browser_download_url;
      heroBtn.textContent = `Download ${tag} Setup`;
    }
    if (portable) {
      document.getElementById("dl-portable-btn").href = portable.browser_download_url;
      document.getElementById("dl-portable-meta").textContent = `${portable.name} (${fmtMiB(portable.size)})`;
    }
    if (cli) {
      document.getElementById("dl-cli-btn").href = cli.browser_download_url;
      document.getElementById("dl-cli-meta").textContent = `${cli.name} (${fmtMiB(cli.size)})`;
    }
    if (sums) {
      document.getElementById("dl-sums-btn").href = sums.browser_download_url;
    }
    const targetName = setup ? setup.name : `AnyVert-${tag}-Setup-win64.zip`;
    document.getElementById("checksum-preview").textContent = `Get-FileHash .\\${targetName} -Algorithm SHA256`;
  }

  document.getElementById("copy-verify-btn").addEventListener("click", (e) => {
    const cmd = document.getElementById("checksum-preview").textContent;
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(cmd).then(() => {
        e.target.textContent = "Copied!";
        setTimeout(() => { e.target.textContent = "Copy PowerShell Check"; }, 1800);
      });
    }
  });

  const cacheKey = "anyvert_latest_release_v1";
  const cached = sessionStorage.getItem(cacheKey);
  if (cached) {
    try {
      const parsed = JSON.parse(cached);
      if (Date.now() - parsed.ts < 600000) {
        applyReleaseData(parsed.data);
        return;
      }
    } catch (_) {}
  }

  fetch(RELEASE_API)
    .then((r) => (r.ok ? r.json() : Promise.reject(new Error("GitHub API error"))))
    .then((rel) => {
      sessionStorage.setItem(cacheKey, JSON.stringify({ ts: Date.now(), data: rel }));
      applyReleaseData(rel);
    })
    .catch(() => {
      document.getElementById("release-status").innerHTML =
        `GitHub API unavailable or rate-limited — <a href="${FALLBACK_URL}" target="_blank" rel="noopener" style="text-decoration:underline">open GitHub Releases directly</a>.`;
    });
})();
