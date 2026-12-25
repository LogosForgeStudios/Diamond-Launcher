(() => {
  const REPO = "LogosForgeStudios/Diamond-Launcher";
  const RELEASES_URL = `https://github.com/${REPO}/releases`;
  const API_LATEST = `https://api.github.com/repos/${REPO}/releases/latest`;
  const API_ALL = `https://api.github.com/repos/${REPO}/releases?per_page=5`;

  const state = {
    selectedAbi: "arm64-v8a",
    release: null,
    assetsByAbi: {},
    shaAsset: null,
  };

  const elTitle = document.getElementById("release-title");
  const elStatus = document.getElementById("release-status");
  const elApkName = document.getElementById("selected-apk-name");
  const elApkDetail = document.getElementById("selected-apk-detail");
  const elDownloadBtn = document.getElementById("direct-download-btn");
  const elShaLink = document.getElementById("sha256-link");
  const elAllRelLink = document.getElementById("all-releases-link");
  const elHeroBtn = document.getElementById("hero-download-btn");

  function formatBytes(bytes) {
    if (!bytes || Number.isNaN(bytes)) return "";
    const mb = bytes / (1024 * 1024);
    return `${mb.toFixed(1)} MB`;
  }

  function matchAbi(name) {
    const lower = name.toLowerCase();
    if (!lower.endsWith(".apk")) return null;
    if (lower.includes("arm64-v8a")) return "arm64-v8a";
    if (lower.includes("armeabi-v7a")) return "armeabi-v7a";
    if (lower.includes("x86_64")) return "x86_64";
    if (lower.includes("x86")) return "x86";
    if (lower.includes("universal")) return "universal";
    return null;
  }

  function renderSelectedAbi() {
    const abi = state.selectedAbi;
    const asset = state.assetsByAbi[abi];
    if (asset) {
      elApkName.textContent = asset.name;
      const size = formatBytes(asset.size);
      const count = typeof asset.download_count === "number" ? `${asset.download_count.toLocaleString()} downloads` : "";
      elApkDetail.textContent = [size, "Signed by LogosForge Studios", count].filter(Boolean).join(" • ");
      elDownloadBtn.href = asset.browser_download_url;
      elDownloadBtn.textContent = `Download ${abi} APK`;
    } else if (state.release) {
      elApkName.textContent = `Diamond-Launcher-${state.release.tag_name}-${abi}.apk`;
      elApkDetail.textContent = "Open GitHub Releases to download available APKs for this release";
      elDownloadBtn.href = state.release.html_url || RELEASES_URL;
      elDownloadBtn.textContent = "Open GitHub Releases";
    } else {
      elApkName.textContent = `Diamond-Launcher-${abi}.apk`;
      elApkDetail.textContent = "Signed release APK from GitHub Releases (or latest CI artifact build)";
      elDownloadBtn.href = RELEASES_URL;
      elDownloadBtn.textContent = "Open GitHub Releases";
    }
  }

  async function loadLatestRelease() {
    try {
      let res = await fetch(API_LATEST, { headers: { Accept: "application/vnd.github+json" } });
      let rel = null;
      if (res.ok) {
        rel = await res.json();
      } else {
        const listRes = await fetch(API_ALL, { headers: { Accept: "application/vnd.github+json" } });
        if (listRes.ok) {
          const list = await listRes.json();
          if (Array.isArray(list) && list.length > 0) rel = list[0];
        }
      }

      if (!rel) {
        elTitle.textContent = "Diamond Launcher v1.0.0.000";
        elStatus.textContent = "Release build is publishing on GitHub Actions. Check Releases or CI Builds for the latest signed APK.";
        renderSelectedAbi();
        return;
      }

      state.release = rel;
      const assets = Array.isArray(rel.assets) ? rel.assets : [];
      assets.forEach((a) => {
        const abi = matchAbi(a.name || "");
        if (abi) state.assetsByAbi[abi] = a;
        if ((a.name || "").toLowerCase().includes("sha256")) state.shaAsset = a;
      });

      const published = rel.published_at ? new Date(rel.published_at).toLocaleDateString(undefined, { year: "numeric", month: "short", day: "numeric" }) : "";
      elTitle.textContent = rel.name || `Diamond Launcher ${rel.tag_name}`;
      elStatus.textContent = published ? `Published ${published} • ${rel.tag_name}` : rel.tag_name;
      if (rel.html_url) elAllRelLink.href = rel.html_url;
      if (state.shaAsset) elShaLink.href = state.shaAsset.browser_download_url;
      const primaryApk = state.assetsByAbi["arm64-v8a"] || state.assetsByAbi["universal"] || Object.values(state.assetsByAbi)[0];
      if (primaryApk && elHeroBtn) {
        elHeroBtn.href = primaryApk.browser_download_url;
        elHeroBtn.textContent = `Download ${rel.tag_name} (ARM64)`;
      }
      renderSelectedAbi();
    } catch {
      elTitle.textContent = "Diamond Launcher Releases";
      elStatus.textContent = "Download the latest signed APK directly from GitHub Releases.";
      renderSelectedAbi();
    }
  }

  // ABI selector tabs
  document.querySelectorAll(".abi-tab").forEach((btn) => {
    btn.addEventListener("click", () => {
      document.querySelectorAll(".abi-tab").forEach((b) => {
        b.classList.remove("active");
        b.setAttribute("aria-selected", "false");
      });
      btn.classList.add("active");
      btn.setAttribute("aria-selected", "true");
      state.selectedAbi = btn.dataset.abi;
      renderSelectedAbi();
    });
  });

  // Native <dialog> lightbox for screenshots
  const lightbox = document.getElementById("lightbox");
  const lbImg = document.getElementById("lightbox-img");
  const lbCaption = document.getElementById("lightbox-caption");
  const lbClose = document.getElementById("lightbox-close");

  document.querySelectorAll("[data-full]").forEach((trigger) => {
    trigger.addEventListener("click", () => {
      lbImg.src = trigger.dataset.full;
      lbImg.alt = trigger.dataset.caption || "Diamond Launcher screenshot";
      lbCaption.textContent = trigger.dataset.caption || "";
      lightbox.showModal();
    });
  });

  lbClose.addEventListener("click", () => lightbox.close());
  lightbox.addEventListener("click", (e) => {
    if (e.target === lightbox) lightbox.close();
  });

  loadLatestRelease();
})();
