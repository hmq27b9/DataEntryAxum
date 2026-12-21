// viewsWebVanilla/components/header/headerLoader.js
//
// Usage in any page:
//   <div id="header-slot"></div>
//   <script src="/viewsWebVanilla/components/header/headerLoader.js"></script>
//
// The loader replaces #header-slot with header.html, injects header.css once,
// highlights the current nav link, and wires the logout button.

(async function loadHeader() {
  const slot = document.getElementById("header-slot");
  if (!slot) {
    console.warn("headerLoader: #header-slot not found");
    return;
  }

  const base = "/viewsWebVanilla/components/header";

  // 1. Inject the stylesheet once (if not already present).
  if (!document.querySelector(`link[data-header-css]`)) {
    const link = document.createElement("link");
    link.rel = "stylesheet";
    link.href = `${base}/header.css`;
    link.dataset.headerCss = "1";
    document.head.appendChild(link);
  }

  // 2. Fetch and inject the markup.
  const html = await (
    await fetch(`${base}/header.html`, { cache: "no-cache" })
  ).text();
  slot.outerHTML = html;

  // 3. Highlight the active nav link.
  const path = location.pathname;
  document.querySelectorAll(".nav-link").forEach((a) => {
    if (a.dataset.path === path) a.classList.add("active");
  });

  // 4. Wire logout.
  const logout = document.getElementById("header-logout");
  if (logout) {
    logout.addEventListener("click", async () => {
      try {
        await fetch("/api/auth/logout", {
          method: "POST",
          credentials: "include",
        });
      } finally {
        localStorage.removeItem("token");
        window.location.href = "/login";
      }
    });
  }
})();
