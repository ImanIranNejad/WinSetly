"use strict";

// WinSetly Web UI: no framework, polls the JSON API, EN/FA with RTL,
// dark by default with a light toggle. Preferences persist locally.

const STRINGS = {
  en: {
    tagline: "Windows deployment over your network",
    nav_live: "Live installations", nav_images: "Images", nav_drivers: "Drivers",
    nav_profiles: "Profiles", nav_logs: "Logs", nav_settings: "Settings",
    server_online: "Server online",
    live_title: "Live installations",
    live_sub: "Machines installing Windows right now, updated automatically.",
    stat_active: "Active", stat_completed: "Completed", stat_failed: "Failed",
    live_empty: "No machines yet. Boot a computer from the network and it will appear here.",
    images_sub: "Windows images served to installing machines.",
    images_body: "Place Windows 7, 10 and 11 images (install.wim / install.esd) in the server images folder. Files found in the images folder are listed above.",
    drivers_sub: "Critical WinPE boot drivers and post-install driver packs.",
    drivers_body: "Network and storage drivers needed for WinPE to see the disk and the network live in the boot drivers folder. Files found in the drivers folder are listed above.",
    profiles_sub: "Reusable install setups. Passwords are never stored in a profile.",
    profiles_empty: "No profiles yet. Create the first one below.",
    profile_new: "New profile", profile_name: "Name", profile_windows: "Windows",
    profile_create: "Create profile", profile_delete: "Delete",
    logs_sub: "Categorized deployment and server activity.", log_all: "All",
    logs_empty: "Nothing logged yet.",
    settings_sub: "Server configuration.",
    appearance_title: "Appearance & themes",
    appearance_sub: "Pick a theme and light/dark mode. It applies instantly and is saved on this device.",
    mode_dark: "Dark", mode_light: "Light", mode_system: "System", theme_selected: "✓ Selected",
    settings_body: "Bind address, data directory and the admin account are configured with environment variables (WINSETLY_BIND, WINSETLY_DATA_DIR, WINSETLY_ADMIN_USER, WINSETLY_ADMIN_PASSWORD). See Getting Started. Update checks will live here.",
    apps: "apps",
  },
  fa: {
    tagline: "نصب ویندوز از طریق شبکه",
    nav_live: "نصب‌های در حال انجام", nav_images: "ایمیج‌ها", nav_drivers: "درایورها",
    nav_profiles: "پروفایل‌ها", nav_logs: "لاگ‌ها", nav_settings: "تنظیمات",
    server_online: "سرور آنلاین است",
    live_title: "نصب‌های در حال انجام",
    live_sub: "سیستم‌هایی که همین حالا در حال نصب ویندوز هستند؛ خودکار به‌روز می‌شود.",
    stat_active: "فعال", stat_completed: "تمام‌شده", stat_failed: "ناموفق",
    live_empty: "هنوز سیستمی نیست. یک کامپیوتر را از شبکه بوت کنید تا اینجا دیده شود.",
    images_sub: "ایمیج‌های ویندوزی که به سیستم‌های در حال نصب داده می‌شود.",
    images_body: "ایمیج‌های ویندوز ۷، ۱۰ و ۱۱ (install.wim / install.esd) را در پوشه ایمیج‌های سرور بگذارید. فایل‌های موجود در پوشه ایمیج‌ها در بالا فهرست شده‌اند.",
    drivers_sub: "درایورهای حیاتی بوت WinPE و پک‌های درایور پس از نصب.",
    drivers_body: "درایورهای شبکه و دیسک که WinPE برای دیدن دیسک و شبکه لازم دارد در پوشه درایورهای بوت قرار می‌گیرند. فایل‌های موجود در پوشه درایورها در بالا فهرست شده‌اند.",
    profiles_sub: "تنظیمات نصب قابل استفاده مجدد. رمز عبور هرگز داخل پروفایل ذخیره نمی‌شود.",
    profiles_empty: "هنوز پروفایلی نیست. اولین را پایین بسازید.",
    profile_new: "پروفایل جدید", profile_name: "نام", profile_windows: "ویندوز",
    profile_create: "ساخت پروفایل", profile_delete: "حذف",
    logs_sub: "فعالیت‌های نصب و سرور، دسته‌بندی‌شده.", log_all: "همه",
    logs_empty: "هنوز چیزی ثبت نشده است.",
    settings_sub: "پیکربندی سرور.",
    appearance_title: "ظاهر و تم‌ها",
    appearance_sub: "تم و حالت روشن/تیره را انتخاب کنید؛ همان لحظه اعمال و روی همین دستگاه ذخیره می‌شود.",
    mode_dark: "تیره", mode_light: "روشن", mode_system: "سیستم", theme_selected: "✓ انتخاب شده",
    settings_body: "آدرس گوش‌دادن، پوشه داده و حساب مدیر با متغیرهای محیطی تنظیم می‌شوند (WINSETLY_BIND، WINSETLY_DATA_DIR، WINSETLY_ADMIN_USER، WINSETLY_ADMIN_PASSWORD). راهنمای شروع را ببینید. بررسی به‌روزرسانی اینجا خواهد بود.",
    apps: "برنامه",
  },
};

let lang = localStorage.getItem("winsetly-lang") || "en";
// Mode: "dark" (default), "light", or "system" (follows the OS here;
// the WinPE installer has no reliable OS preference, so it offers
// dark/light only and defaults to dark).
let theme = localStorage.getItem("winsetly-theme") || "dark";
let themeId = localStorage.getItem("winsetly-theme-id") || "graphite-amber";
// Preview colors mirror winsetly-core::theme.
const THEMES = [
  { id: "graphite-amber", en: "Graphite Amber", fa: "گرافیت و کهربایی",
    dark: ["#191a1e", "#26282e", "#e8a33d"], light: ["#f4f2ec", "#f7f5ef", "#9a6206"] },
  { id: "midnight-blue", en: "Midnight Blue", fa: "آبی نیمه‌شب",
    dark: ["#0d1420", "#1a2942", "#4f9cf9"], light: ["#eef3fa", "#e3ecf7", "#1663c7"] },
  { id: "forest", en: "Forest", fa: "جنگلی",
    dark: ["#101713", "#1f2d24", "#4cc38a"], light: ["#f0f5f1", "#e4efe7", "#177245"] },
  { id: "copper-plum", en: "Copper Plum", fa: "مسی و آلویی",
    dark: ["#1c1418", "#31232b", "#d97b4f"], light: ["#faf3f0", "#f6e8e2", "#a34d1f"] },
];
let logLevel = "all";

const $ = (sel) => document.querySelector(sel);
const $$ = (sel) => document.querySelectorAll(sel);

function applyLang() {
  document.documentElement.lang = lang;
  document.documentElement.dir = lang === "fa" ? "rtl" : "ltr";
  $$("[data-i18n]").forEach((el) => {
    const text = STRINGS[lang][el.dataset.i18n];
    if (text) el.textContent = text;
  });
  $("#lang-en").classList.toggle("active", lang === "en");
  $("#lang-fa").classList.toggle("active", lang === "fa");
  localStorage.setItem("winsetly-lang", lang);
  renderThemeCards(effectiveMode());
}

function effectiveMode() {
  if (theme !== "system") return theme;
  return window.matchMedia("(prefers-color-scheme: light)").matches ? "light" : "dark";
}

function applyTheme() {
  const mode = effectiveMode();
  document.documentElement.dataset.theme = mode;
  document.documentElement.dataset.themeId = themeId;
  $("#theme-icon").textContent = mode === "dark" ? "☾" : "☀";
  localStorage.setItem("winsetly-theme", theme);
  localStorage.setItem("winsetly-theme-id", themeId);
  renderThemeCards(mode);
  ["dark", "light", "system"].forEach((m) => {
    const btn = $("#mode-" + m);
    if (btn) btn.classList.toggle("active", theme === m);
  });
}

function renderThemeCards(mode) {
  const grid = $("#theme-grid");
  if (!grid) return;
  grid.innerHTML = "";
  THEMES.forEach((t) => {
    const [bg, panel, accent] = t[mode];
    const card = document.createElement("button");
    card.type = "button";
    card.className = "theme-card" + (t.id === themeId ? " selected" : "");
    card.setAttribute("aria-pressed", t.id === themeId ? "true" : "false");
    card.innerHTML =
      '<div class="theme-preview" style="background:' + bg + '">' +
      '<div class="bar" style="background:' + panel + '"></div>' +
      '<div class="row"><div class="swatch" style="background:' + accent + '"></div>' +
      '<div class="grow" style="background:' + panel + '"></div></div></div>' +
      '<div class="theme-name"></div><div class="theme-selected"></div>';
    card.querySelector(".theme-name").textContent = t[lang] || t.en;
    card.querySelector(".theme-selected").textContent =
      t.id === themeId ? STRINGS[lang].theme_selected : "";
    card.addEventListener("click", () => { themeId = t.id; applyTheme(); });
    grid.appendChild(card);
  });
}

window.matchMedia("(prefers-color-scheme: light)")
  .addEventListener("change", () => { if (theme === "system") applyTheme(); });

$("#lang-en").addEventListener("click", () => { lang = "en"; applyLang(); refresh(); });
$("#lang-fa").addEventListener("click", () => { lang = "fa"; applyLang(); refresh(); });
$("#theme-toggle").addEventListener("click", () => {
  theme = effectiveMode() === "dark" ? "light" : "dark";
  applyTheme();
});
["dark", "light", "system"].forEach((m) => {
  const btn = $("#mode-" + m);
  if (btn) btn.addEventListener("click", () => { theme = m; applyTheme(); });
});

$$(".nav-item").forEach((item) => {
  item.addEventListener("click", () => {
    $$(".nav-item").forEach((n) => n.classList.toggle("active", n === item));
    $$(".view").forEach((v) => v.classList.toggle("active", v.id === "view-" + item.dataset.view));
    refresh();
  });
});

$$(".chip").forEach((chip) => {
  chip.addEventListener("click", () => {
    logLevel = chip.dataset.level;
    $$(".chip").forEach((c) => c.classList.toggle("active", c === chip));
    refresh();
  });
});

async function api(path, options) {
  const res = await fetch(path, Object.assign({ credentials: "same-origin" }, options));
  if (!res.ok) throw new Error(path + " -> " + res.status);
  return res.status === 204 ? null : res.json();
}

function esc(text) {
  const div = document.createElement("div");
  div.textContent = text == null ? "" : String(text);
  return div.innerHTML;
}

async function refreshMachines() {
  const machines = await api("/api/machines");
  const done = machines.filter((m) => m.state === "Completed").length;
  const failed = machines.filter((m) => m.state === "Failed").length;
  $("#stat-active").textContent = machines.length - done - failed;
  $("#stat-completed").textContent = done;
  $("#stat-failed").textContent = failed;
  $("#machines-empty").style.display = machines.length ? "none" : "";
  $("#machines").innerHTML = machines.map((m) => {
    const badge = m.state === "Completed" ? "done" : m.state === "Failed" ? "failed" : "";
    return `<div class="machine">
      <div class="machine-head">
        <div>
          <div class="machine-name">${esc(m.info.hostname)}</div>
          <div class="machine-meta">${esc(m.info.ip)} · ${esc(m.info.model)} · ${esc(m.info.firmware)}</div>
        </div>
        <span class="badge ${badge}">${esc(m.state)}</span>
      </div>
      <div class="progress ${badge}"><div style="width:${m.percent}%"></div></div>
      <div class="machine-meta">${m.percent}% · ${esc(m.message)}</div>
    </div>`;
  }).join("");
}

const WINDOWS_LABEL = { windows7: "Windows 7", windows10: "Windows 10", windows11: "Windows 11" };

async function refreshProfiles() {
  const profiles = await api("/api/profiles");
  $("#profiles-empty").style.display = profiles.length ? "none" : "";
  $("#profiles").innerHTML = profiles.map((p) => `
    <div class="machine">
      <div class="machine-head">
        <div>
          <div class="machine-name">${esc(p.name)}</div>
          <div class="machine-meta">${WINDOWS_LABEL[p.windows] || esc(p.windows)} ${esc(p.edition)} · ${p.app_count} ${STRINGS[lang].apps}</div>
        </div>
        <button class="danger" data-delete="${esc(p.id)}" type="button">${STRINGS[lang].profile_delete}</button>
      </div>
    </div>`).join("");
  $$("[data-delete]").forEach((btn) => {
    btn.addEventListener("click", async () => {
      await api("/api/profiles/" + encodeURIComponent(btn.dataset.delete), { method: "DELETE" });
      refresh();
    });
  });
}

async function refreshLogs() {
  const logs = await api("/api/logs");
  const shown = logs.filter((l) => logLevel === "all" || l.level === logLevel);
  $("#logs-empty").style.display = shown.length ? "none" : "";
  $("#logs").innerHTML = shown.map((l) => {
    const time = new Date(l.timestamp_unix * 1000).toLocaleTimeString();
    return `<div class="log-row">
      <span class="log-time">${time}</span>
      <span class="log-level ${esc(l.level)}">${esc(l.level.toUpperCase())}</span>
      <span class="log-cat">${esc(l.category)}</span>
      <span>${esc(l.message)}</span>
    </div>`;
  }).join("");
}

function fmtSize(bytes) {
  const units = ["B", "KB", "MB", "GB", "TB"];
  let n = bytes, i = 0;
  while (n >= 1024 && i < units.length - 1) { n /= 1024; i++; }
  return n.toFixed(i ? 1 : 0) + " " + units[i];
}

async function refreshFiles(kind, elementId) {
  const data = await api("/api/files/" + kind);
  document.querySelector(elementId).innerHTML = data.files.length
    ? data.files.map((f) => `<div class="machine"><div class="machine-head">
        <div class="machine-name">${esc(f.name)}</div>
        <span class="machine-meta">${fmtSize(f.size_bytes)}</span></div></div>`).join("")
    : "";
}

async function refresh() {
  try {
    await api("/api/health");
    $("#server-dot").classList.add("ok");
  } catch (_) {
    $("#server-dot").classList.remove("ok");
    return;
  }
  const active = document.querySelector(".view.active").id;
  try {
    if (active === "view-live") await refreshMachines();
    if (active === "view-profiles") await refreshProfiles();
    if (active === "view-logs") await refreshLogs();
    if (active === "view-images") await refreshFiles("images", "#images-list");
    if (active === "view-drivers") await refreshFiles("drivers", "#drivers-list");
  } catch (_) { /* auth prompt or transient error; next poll retries */ }
}

function slugify(name) {
  const slug = name.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-+|-+$/g, "");
  return slug || "profile-" + Date.now();
}

// Default profile shape; mirrors winsetly-core defaults. The full profile
// editor arrives with the next milestone.
function defaultProfile(name, windows) {
  const edition = windows === "windows7" ? "Ultimate" : "Pro";
  return {
    schema_version: 1,
    id: slugify(name),
    name: name,
    windows: { version: windows, edition: edition, language: "en-US" },
    firmware: "auto",
    partition_mode: "auto",
    locale: {
      time_zone: "Iran Standard Time",
      system_locale: "en-US",
      ui_language: "en-US",
      keyboards: ["0409:00000409", "0429:00000429"],
    },
    user: { username: "Admin", is_admin: true },
    hostname: { prefix: "", source: "serial", fixed_name: "" },
    network: { mode: "dhcp" },
    apps: ["chrome", "firefox-esr", "vlc", "mpc-hc", "office-2024", "winrar", "vc-redist", "directx"],
    tweaks: {
      disable_telemetry: true,
      disable_onedrive_startup: true,
      remove_bloat_apps: true,
      windows_update_enabled: true,
      bitlocker_enabled: false,
      bypass_windows11_requirements: true,
    },
    activation: { mode: "none" },
  };
}

$("#profile-form").addEventListener("submit", async (event) => {
  event.preventDefault();
  const name = $("#profile-name").value.trim();
  const windows = $("#profile-windows").value;
  $("#profile-error").textContent = "";
  try {
    await api("/api/profiles", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(defaultProfile(name, windows)),
    });
    $("#profile-name").value = "";
    refresh();
  } catch (err) {
    $("#profile-error").textContent = String(err);
  }
});

applyLang();
applyTheme();
refresh();
setInterval(refresh, 3000);
