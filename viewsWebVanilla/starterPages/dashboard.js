// viewsWebVanilla/starterPages/dashboard.js
(async () => {
  const token = localStorage.getItem("token");
  const res = await fetch("/api/auth/me", {
    headers: token ? { Authorization: "Bearer " + token } : {},
    credentials: "include",
  });
  if (!res.ok) {
    window.location.href = "/login";
    return;
  }
  const { user } = await res.json();
  document.getElementById("username").textContent = user.username;
  document.getElementById("email").textContent = user.email;
})();
