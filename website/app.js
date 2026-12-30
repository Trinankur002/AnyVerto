(() => {
  const OWNER_REPO = "Trinankur002/AnyVerto";
  const RELEASE_API = `https://api.github.com/repos/${OWNER_REPO}/releases/latest`;
  const FALLBACK_URL = `https://github.com/${OWNER_REPO}/releases/latest`;
  const AUTOPLAY_MS = 4600;
  const FORMAT_COLLAPSE_LIMIT = 9;

  const THEME_LABELS = {
    apple_glass: "Apple Glass",
    native_windows: "Native Windows",
    obsidian: "Obsidian Dark",
    material3_you: "Material 3 You",
    minimalist: "Minimalist",
  };

  // Every theme maps to a multi-slide screenshot deck that leads with that theme's real desktop capture.
  const THEME_DECKS = {
    apple_glass: {
      dark: [
        { tab: "Queue & Waveform", src: "./assets/screenshots/apple-glass-dark.png", alt: "AnyVerto Apple Glass Dark Queue & Audio Waveform Inspector" },
        { tab: "Home & Presets", src: "./assets/screenshots/home-apple-glass-dark.png", alt: "AnyVerto Home Dashboard & Presets" },
        { tab: "31-Tool Toolbox", src: "./assets/screenshots/toolbox-dark.png", alt: "AnyVerto Searchable 31-Tool Toolbox" },
        { tab: "Ctrl+K Palette", src: "./assets/screenshots/command-palette-dark.png", alt: "AnyVerto Ctrl+K Command Palette" },
        { tab: "Settings & Themes", src: "./assets/screenshots/apple-glass-settings.png", alt: "AnyVerto Settings & 5-Theme Gallery" },
      ],
      light: [
        { tab: "Queue & Crop (Light)", src: "./assets/screenshots/apple-glass-light.png", alt: "AnyVerto Apple Glass Light Queue & Image Crop Inspector" },
        { tab: "Light Comparison", src: "./assets/screenshots/minimalist-light.png", alt: "AnyVerto Minimalist Light Mode Comparison" },
        { tab: "Home & Presets", src: "./assets/screenshots/home-apple-glass-dark.png", alt: "AnyVerto Home Dashboard & Presets" },
        { tab: "Settings & Themes", src: "./assets/screenshots/apple-glass-settings.png", alt: "AnyVerto Settings & 5-Theme Gallery" },
      ],
    },
    native_windows: {
      dark: [
        { tab: "Fluent Queue", src: "./assets/screenshots/windows-dark.png", alt: "AnyVerto Native Windows Fluent Dark Queue & Inspector" },
        { tab: "Home & Presets", src: "./assets/screenshots/home-apple-glass-dark.png", alt: "AnyVerto Home Dashboard & Presets" },
        { tab: "31-Tool Toolbox", src: "./assets/screenshots/toolbox-dark.png", alt: "AnyVerto Searchable 31-Tool Toolbox" },
        { tab: "Ctrl+K Palette", src: "./assets/screenshots/command-palette-dark.png", alt: "AnyVerto Ctrl+K Command Palette" },
        { tab: "Settings & Themes", src: "./assets/screenshots/apple-glass-settings.png", alt: "AnyVerto Settings & 5-Theme Gallery" },
      ],
      light: [
        { tab: "Fluent Queue", src: "./assets/screenshots/windows-dark.png", alt: "AnyVerto Native Windows Fluent Queue & Inspector" },
        { tab: "Light Crop View", src: "./assets/screenshots/apple-glass-light.png", alt: "AnyVerto Light Mode Queue & Image Crop Inspector" },
        { tab: "Home & Presets", src: "./assets/screenshots/home-apple-glass-dark.png", alt: "AnyVerto Home Dashboard & Presets" },
        { tab: "Settings & Themes", src: "./assets/screenshots/apple-glass-settings.png", alt: "AnyVerto Settings & 5-Theme Gallery" },
      ],
    },
    obsidian: {
      dark: [
        { tab: "Obsidian Queue", src: "./assets/screenshots/obsidian-dark.png", alt: "AnyVerto Obsidian Dark Queue & Inspector" },
        { tab: "Home & Presets", src: "./assets/screenshots/home-apple-glass-dark.png", alt: "AnyVerto Home Dashboard & Presets" },
        { tab: "31-Tool Toolbox", src: "./assets/screenshots/toolbox-dark.png", alt: "AnyVerto Searchable 31-Tool Toolbox" },
        { tab: "Ctrl+K Palette", src: "./assets/screenshots/command-palette-dark.png", alt: "AnyVerto Ctrl+K Command Palette" },
        { tab: "Settings & Themes", src: "./assets/screenshots/apple-glass-settings.png", alt: "AnyVerto Settings & 5-Theme Gallery" },
      ],
      light: [
        { tab: "Obsidian Queue", src: "./assets/screenshots/obsidian-dark.png", alt: "AnyVerto Obsidian Queue & Inspector" },
        { tab: "Light Crop View", src: "./assets/screenshots/apple-glass-light.png", alt: "AnyVerto Light Mode Queue & Image Crop Inspector" },
        { tab: "31-Tool Toolbox", src: "./assets/screenshots/toolbox-dark.png", alt: "AnyVerto Searchable 31-Tool Toolbox" },
        { tab: "Settings & Themes", src: "./assets/screenshots/apple-glass-settings.png", alt: "AnyVerto Settings & 5-Theme Gallery" },
      ],
    },
    material3_you: {
      dark: [
        { tab: "Material 3 Queue", src: "./assets/screenshots/material3-dark.png", alt: "AnyVerto Material 3 You Dark Queue & Inspector" },
        { tab: "Home & Presets", src: "./assets/screenshots/home-apple-glass-dark.png", alt: "AnyVerto Home Dashboard & Presets" },
        { tab: "31-Tool Toolbox", src: "./assets/screenshots/toolbox-dark.png", alt: "AnyVerto Searchable 31-Tool Toolbox" },
        { tab: "Ctrl+K Palette", src: "./assets/screenshots/command-palette-dark.png", alt: "AnyVerto Ctrl+K Command Palette" },
        { tab: "Settings & Themes", src: "./assets/screenshots/apple-glass-settings.png", alt: "AnyVerto Settings & 5-Theme Gallery" },
      ],
      light: [
        { tab: "Material 3 Queue", src: "./assets/screenshots/material3-dark.png", alt: "AnyVerto Material 3 You Queue & Inspector" },
        { tab: "Light Crop View", src: "./assets/screenshots/apple-glass-light.png", alt: "AnyVerto Light Mode Queue & Image Crop Inspector" },
        { tab: "31-Tool Toolbox", src: "./assets/screenshots/toolbox-dark.png", alt: "AnyVerto Searchable 31-Tool Toolbox" },
        { tab: "Settings & Themes", src: "./assets/screenshots/apple-glass-settings.png", alt: "AnyVerto Settings & 5-Theme Gallery" },
      ],
    },
    minimalist: {
      light: [
        { tab: "Minimalist Queue", src: "./assets/screenshots/minimalist-light.png", alt: "AnyVerto Minimalist Light Queue & Inspector" },
        { tab: "Light Crop View", src: "./assets/screenshots/apple-glass-light.png", alt: "AnyVerto Light Mode Queue & Image Crop Inspector" },
        { tab: "Home & Presets", src: "./assets/screenshots/home-apple-glass-dark.png", alt: "AnyVerto Home Dashboard & Presets" },
        { tab: "31-Tool Toolbox", src: "./assets/screenshots/toolbox-dark.png", alt: "AnyVerto Searchable 31-Tool Toolbox" },
        { tab: "Settings & Themes", src: "./assets/screenshots/apple-glass-settings.png", alt: "AnyVerto Settings & 5-Theme Gallery" },
      ],
      dark: [
        { tab: "Minimalist Queue", src: "./assets/screenshots/minimalist-light.png", alt: "AnyVerto Minimalist Queue & Inspector" },
        { tab: "Obsidian Dark", src: "./assets/screenshots/obsidian-dark.png", alt: "AnyVerto Obsidian Dark Comparison" },
        { tab: "31-Tool Toolbox", src: "./assets/screenshots/toolbox-dark.png", alt: "AnyVerto Searchable 31-Tool Toolbox" },
        { tab: "Ctrl+K Palette", src: "./assets/screenshots/command-palette-dark.png", alt: "AnyVerto Ctrl+K Command Palette" },
        { tab: "Settings & Themes", src: "./assets/screenshots/apple-glass-settings.png", alt: "AnyVerto Settings & 5-Theme Gallery" },
      ],
    },
  };

  const htmlEl = document.documentElement;
  const dropdown = document.getElementById("theme-dropdown");
  const trigger = document.getElementById("theme-trigger");
  const menu = document.getElementById("theme-menu");
  const triggerLabel = document.getElementById("theme-trigger-label");
  const triggerSwatch = document.getElementById("theme-trigger-swatch");
  const modeToggle = document.getElementById("mode-toggle");
  const options = Array.from(menu.querySelectorAll('[role="option"]'));

  let currentTheme = htmlEl.getAttribute("data-theme") || "apple_glass";
  let currentMode = htmlEl.getAttribute("data-mode") || "dark";

  // Carousel state
  const carouselEl = document.getElementById("hero-carousel");
  const tabsEl = document.getElementById("carousel-tabs");
  const dotsEl = document.getElementById("carousel-dots");
  const prevBtn = document.getElementById("carousel-prev");
  const nextBtn = document.getElementById("carousel-next");
  const autoplayBtn = document.getElementById("carousel-autoplay");
  const themeLabelEl = document.getElementById("carousel-theme-label");
  const captionTextEl = document.getElementById("carousel-caption-text");
  const counterEl = document.getElementById("carousel-counter");
  const progressFill = document.getElementById("carousel-progress-fill");
  const imgA = document.getElementById("hero-screenshot");
  const imgB = document.getElementById("hero-screenshot-buffer");
  let activeImg = imgA;
  let bufferImg = imgB;

  const prefersReducedMotion = window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  let autoplayEnabled = !prefersReducedMotion;
  let hoverPaused = false;
  let slideTimer = null;
  let currentDeck = [];
  let slideIndex = 0;

  function restartProgressBar() {
    progressFill.classList.remove("is-running");
    void progressFill.offsetWidth;
    if (autoplayEnabled && !hoverPaused && currentDeck.length > 1) {
      progressFill.classList.add("is-running");
    }
  }

  function scheduleNext() {
    clearTimeout(slideTimer);
    if (!autoplayEnabled || hoverPaused || currentDeck.length <= 1) {
      progressFill.classList.remove("is-running");
      return;
    }
    restartProgressBar();
    slideTimer = setTimeout(() => {
      goToSlide((slideIndex + 1) % currentDeck.length);
    }, AUTOPLAY_MS);
  }

  function updateCarouselIndicators() {
    Array.from(tabsEl.children).forEach((btn, idx) => {
      const active = idx === slideIndex;
      btn.classList.toggle("active", active);
      btn.setAttribute("aria-selected", active ? "true" : "false");
    });
    Array.from(dotsEl.children).forEach((dot, idx) => {
      dot.classList.toggle("active", idx === slideIndex);
    });
    counterEl.textContent = `${slideIndex + 1} / ${currentDeck.length}`;
    const slide = currentDeck[slideIndex];
    if (slide) {
      captionTextEl.textContent = slide.alt.replace(/^AnyVerto\s+/i, "");
    }
  }

  function goToSlide(nextIndex, instant = false) {
    if (!currentDeck.length) return;
    slideIndex = (nextIndex + currentDeck.length) % currentDeck.length;
    const slide = currentDeck[slideIndex];
    if (!slide) return;

    if (instant) {
      activeImg.src = slide.src;
      activeImg.alt = slide.alt;
      activeImg.classList.add("is-active");
      bufferImg.classList.remove("is-active");
    } else if (activeImg.getAttribute("src") !== slide.src) {
      bufferImg.src = slide.src;
      bufferImg.alt = slide.alt;
      bufferImg.setAttribute("aria-hidden", "false");
      activeImg.setAttribute("aria-hidden", "true");
      bufferImg.classList.add("is-active");
      activeImg.classList.remove("is-active");
      const prev = activeImg;
      activeImg = bufferImg;
      bufferImg = prev;
    }

    updateCarouselIndicators();
    scheduleNext();
  }

  function loadDeckForTheme(theme, mode) {
    const deckGroup = THEME_DECKS[theme] || THEME_DECKS.apple_glass;
    currentDeck = deckGroup[mode] || deckGroup.dark || deckGroup.light || [];
    themeLabelEl.textContent = `${THEME_LABELS[theme] || theme} · ${mode === "dark" ? "Dark" : "Light"}`;

    tabsEl.innerHTML = "";
    dotsEl.innerHTML = "";
    currentDeck.forEach((slide, idx) => {
      const tab = document.createElement("button");
      tab.className = "tab-btn";
      tab.type = "button";
      tab.setAttribute("role", "tab");
      tab.textContent = slide.tab;
      tab.addEventListener("click", () => goToSlide(idx));
      tabsEl.appendChild(tab);

      const dot = document.createElement("button");
      dot.className = "carousel-dot";
      dot.type = "button";
      dot.setAttribute("aria-label", `Go to slide ${idx + 1}: ${slide.tab}`);
      dot.addEventListener("click", () => goToSlide(idx));
      dotsEl.appendChild(dot);
    });

    slideIndex = 0;
    goToSlide(0, false);
  }

  function setAutoplay(enabled) {
    autoplayEnabled = enabled;
    autoplayBtn.textContent = enabled ? "Pause" : "Play";
    autoplayBtn.setAttribute("aria-label", enabled ? "Pause slideshow" : "Play slideshow");
    scheduleNext();
  }

  prevBtn.addEventListener("click", () => goToSlide(slideIndex - 1));
  nextBtn.addEventListener("click", () => goToSlide(slideIndex + 1));
  autoplayBtn.addEventListener("click", () => setAutoplay(!autoplayEnabled));

  carouselEl.addEventListener("keydown", (e) => {
    if (e.key === "ArrowLeft") {
      e.preventDefault();
      goToSlide(slideIndex - 1);
    } else if (e.key === "ArrowRight") {
      e.preventDefault();
      goToSlide(slideIndex + 1);
    }
  });
  carouselEl.addEventListener("mouseenter", () => {
    hoverPaused = true;
    scheduleNext();
  });
  carouselEl.addEventListener("mouseleave", () => {
    hoverPaused = false;
    scheduleNext();
  });
  carouselEl.addEventListener("focusin", () => {
    hoverPaused = true;
    scheduleNext();
  });
  carouselEl.addEventListener("focusout", (e) => {
    if (!carouselEl.contains(e.relatedTarget)) {
      hoverPaused = false;
      scheduleNext();
    }
  });

  // Custom theme dropdown controller
  function closeDropdown(returnFocus = false) {
    menu.hidden = true;
    trigger.setAttribute("aria-expanded", "false");
    if (returnFocus) trigger.focus();
  }

  function openDropdown() {
    menu.hidden = false;
    trigger.setAttribute("aria-expanded", "true");
    const selected = options.find((o) => o.dataset.value === currentTheme) || options[0];
    if (selected) selected.focus();
  }

  function applyTheme(theme, mode) {
    currentTheme = theme;
    currentMode = mode;
    htmlEl.setAttribute("data-theme", theme);
    htmlEl.setAttribute("data-mode", mode);
    modeToggle.textContent = mode === "dark" ? "Dark" : "Light";

    triggerLabel.textContent = THEME_LABELS[theme] || theme;
    triggerSwatch.setAttribute("data-swatch", theme);
    options.forEach((opt) => {
      opt.setAttribute("aria-selected", opt.dataset.value === theme ? "true" : "false");
    });

    loadDeckForTheme(theme, mode);
  }

  trigger.addEventListener("click", () => {
    if (menu.hidden) openDropdown();
    else closeDropdown(false);
  });

  trigger.addEventListener("keydown", (e) => {
    if (e.key === "ArrowDown" || e.key === "ArrowUp" || e.key === "Enter" || e.key === " ") {
      e.preventDefault();
      openDropdown();
    }
  });

  options.forEach((opt, idx) => {
    opt.addEventListener("click", () => {
      applyTheme(opt.dataset.value, currentMode);
      closeDropdown(true);
    });
    opt.addEventListener("keydown", (e) => {
      if (e.key === "ArrowDown") {
        e.preventDefault();
        options[(idx + 1) % options.length].focus();
      } else if (e.key === "ArrowUp") {
        e.preventDefault();
        options[(idx - 1 + options.length) % options.length].focus();
      } else if (e.key === "Enter" || e.key === " ") {
        e.preventDefault();
        applyTheme(opt.dataset.value, currentMode);
        closeDropdown(true);
      } else if (e.key === "Escape") {
        e.preventDefault();
        closeDropdown(true);
      } else if (e.key === "Tab") {
        closeDropdown(false);
      }
    });
  });

  document.addEventListener("click", (e) => {
    if (!dropdown.contains(e.target)) closeDropdown(false);
  });

  modeToggle.addEventListener("click", () => {
    const next = currentMode === "dark" ? "light" : "dark";
    applyTheme(currentTheme, next);
  });

  // Interactive 5-theme gallery cards
  document.querySelectorAll(".theme-gallery-card").forEach((card) => {
    const activate = () => {
      applyTheme(card.dataset.pickTheme, card.dataset.pickMode);
      window.scrollTo({ top: 0, behavior: prefersReducedMotion ? "auto" : "smooth" });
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
  const footerEl = document.getElementById("formats-footer");
  const showingEl = document.getElementById("formats-showing");
  const toggleBtn = document.getElementById("formats-toggle-btn");
  let allFormats = [];
  let activeCat = "All";
  let showAllFormats = false;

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
      footerEl.hidden = true;
      return;
    }

    const isFiltered = activeCat !== "All" || q.length > 0;
    const shouldClamp = !showAllFormats && !isFiltered && list.length > FORMAT_COLLAPSE_LIMIT;
    const visibleList = shouldClamp ? list.slice(0, FORMAT_COLLAPSE_LIMIT) : list;

    const frag = document.createDocumentFragment();
    for (const f of visibleList) {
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
        for (const t of outs.slice(0, 5)) {
          const chip = document.createElement("span");
          chip.className = "chip";
          chip.textContent = `→ ${t}`;
          targets.appendChild(chip);
        }
        if (outs.length > 5) {
          const more = document.createElement("span");
          more.className = "chip";
          more.textContent = `+${outs.length - 5}`;
          targets.appendChild(more);
        }
      }

      card.append(head, cat, targets);
      frag.appendChild(card);
    }
    grid.appendChild(frag);

    if (!isFiltered && list.length > FORMAT_COLLAPSE_LIMIT) {
      footerEl.hidden = false;
      showingEl.textContent = `Showing ${visibleList.length} of ${list.length} formats`;
      toggleBtn.textContent = showAllFormats ? "Show fewer formats" : `Show all ${list.length} formats`;
    } else if (isFiltered) {
      footerEl.hidden = false;
      showingEl.textContent = `${list.length} matching format${list.length === 1 ? "" : "s"}`;
      toggleBtn.style.display = "none";
      return;
    } else {
      footerEl.hidden = true;
    }
    toggleBtn.style.display = "";
  }

  toggleBtn.addEventListener("click", () => {
    showAllFormats = !showAllFormats;
    renderFormats();
  });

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
    const tag = rel.tag_name || "v1.1.2";
    const statusEl = document.getElementById("release-status");
    const published = rel.published_at ? new Date(rel.published_at).toLocaleDateString() : "";
    statusEl.textContent = `Latest GitHub Release: ${tag}${published ? ` · Published ${published}` : ""}`;

    document.querySelectorAll('[data-role="ver-badge"]').forEach((b, i) => {
      b.textContent = i === 0 ? `${tag} · Recommended` : `${tag} · No Install`;
    });

    const portable = rel.assets.find((a) => /Portable-win64\.zip$/i.test(a.name));
    const setup = rel.assets.find((a) => /Setup-.*-win64\.exe$/i.test(a.name) || /Setup-win64\.zip$/i.test(a.name));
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
    const targetName = setup ? setup.name : `AnyVerto-Setup-${tag}-win64.exe`;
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

  // Initialize theme + carousel immediately
  autoplayBtn.textContent = autoplayEnabled ? "Pause" : "Play";
  applyTheme(currentTheme, currentMode);

  const cacheKey = "anyverto_latest_release_v2";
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
