// viewsWebVanilla/dataEntryPostgresPages/dataEntryPostgres.js
(() => {
  const API = "/api/data-entry-postgres";
  const FIELDS = ["fieldA", "fieldB", "fieldC"];

  const tbody = document.getElementById("gridBody");
  const errorBox = document.getElementById("errorBox");
  const saveAllBtn = document.getElementById("saveAllBtn");
  const addRowBtn = document.getElementById("addRowBtn");

  let uidCounter = 0;
  let rows = [];

  const toRow = (entry = {}) => ({
    uid: `row-${++uidCounter}`,
    id: entry.id ?? null,
    fieldA: entry.fieldA ?? "",
    fieldB: entry.fieldB ?? "",
    fieldC: entry.fieldC ?? "",
    dirty: false,
    saving: false,
  });

  const authHeader = () => {
    const token = localStorage.getItem("token");
    return token ? { Authorization: `Bearer ${token}` } : {};
  };
  const showError = (msg) => {
    errorBox.textContent = msg;
    errorBox.style.display = "block";
  };
  const clearError = () => {
    errorBox.style.display = "none";
  };
  const updateSaveButton = () => {
    saveAllBtn.disabled = !rows.some((r) => r.dirty);
  };
  const escapeAttr = (s) => s.replace(/&/g, "&amp;").replace(/"/g, "&quot;");
  const findInput = (row, field) =>
    tbody.querySelector(`[data-cell="${row.uid}:${field}"]`);

  function render() {
    // remember the focused cell so a re-render does not drop it
    const focused = document.activeElement?.dataset.cell;
    tbody.innerHTML = "";
    updateSaveButton();

    if (rows.length === 0) {
      tbody.innerHTML = `<tr><td colspan="6" class="empty-cell">no entries — click "+ row" to add one</td></tr>`;
      return;
    }

    rows.forEach((row, rowIndex) => {
      const tr = document.createElement("tr");
      if (row.dirty) tr.classList.add("dirty-row");
      tr.innerHTML = `
              <td class="td td-row-num">${rowIndex + 1}</td>
              <td class="td td-id" title="${row.id ?? "unsaved"}">${row.id?.slice(0, 8) ?? "—"}</td>
              ${FIELDS.map(
                (field) => `
                  <td class="td">
                    <input class="cell" data-cell="${row.uid}:${field}" value="${escapeAttr(row[field])}" />
                  </td>`,
              ).join("")}
              <td class="td td-action">
                <button class="icon-button" title="delete row">×</button>
              </td>`;
      tbody.appendChild(tr);

      tr.querySelectorAll(".cell").forEach((input, fieldIdx) => {
        input.addEventListener("input", () => {
          row[FIELDS[fieldIdx]] = input.value;
          row.dirty = true;
          tr.classList.add("dirty-row");
          updateSaveButton();
        });
        input.addEventListener("blur", (e) => {
          if (tr.contains(e.relatedTarget)) return;
          saveRow(row);
        });
        input.addEventListener("keydown", (e) =>
          handleKeyDown(e, rowIndex, fieldIdx),
        );
      });

      tr.querySelector(".icon-button").addEventListener("click", () =>
        removeRow(row),
      );
    });

    if (focused) tbody.querySelector(`[data-cell="${focused}"]`)?.focus();
  }

  function focusCell(rowIndex, fieldIdx) {
    const row = rows[rowIndex];
    if (row) findInput(row, FIELDS[fieldIdx])?.focus();
  }

  function addRow() {
    rows.push(toRow());
    render();
    focusCell(rows.length - 1, 0);
  }

  function handleKeyDown(e, rowIndex, fieldIdx) {
    const last = FIELDS.length - 1;
    const isLastRow = rowIndex === rows.length - 1;

    if (e.key === "Enter") {
      e.preventDefault();
      if (fieldIdx < last) focusCell(rowIndex, fieldIdx + 1);
      else if (!isLastRow) focusCell(rowIndex + 1, 0);
      else addRow();
    } else if (
      e.key === "Tab" &&
      e.shiftKey &&
      fieldIdx === 0 &&
      rowIndex > 0
    ) {
      e.preventDefault();
      focusCell(rowIndex - 1, last);
    } else if (
      e.key === "Tab" &&
      !e.shiftKey &&
      fieldIdx === last &&
      !isLastRow
    ) {
      e.preventDefault();
      focusCell(rowIndex + 1, 0);
    } else if (e.key === "Escape") {
      e.target.blur();
    }
  }

  async function removeRow(row) {
    if (row.id !== null) {
      const res = await fetch(`${API}/${row.id}`, {
        method: "DELETE",
        headers: authHeader(),
        credentials: "include",
      });
      if (!res.ok) {
        showError("Delete failed");
        return;
      }
    }
    rows = rows.filter((r) => r !== row);
    render();
  }

  async function saveRow(row) {
    if (!rows.includes(row) || !row.dirty || row.saving) return;
    if (!row.fieldA.trim() || !row.fieldB.trim()) {
      showError("field_a and field_b are required to save");
      return;
    }

    row.saving = true;
    clearError();
    const sent = FIELDS.map((field) => row[field]);
    const [fieldA, fieldB, fieldC] = sent;

    try {
      const res = await fetch(row.id === null ? API : `${API}/${row.id}`, {
        method: row.id === null ? "POST" : "PUT",
        headers: {
          "Content-Type": "application/json",
          ...authHeader(),
        },
        credentials: "include",
        body: JSON.stringify({
          fieldA,
          fieldB,
          fieldC: fieldC || null,
        }),
      });
      if (!res.ok) throw new Error("Save failed");

      const data = await res.json();
      row.id = data.entry.id;
      // stays dirty if the user kept typing while the request was running
      row.dirty = FIELDS.some((field, i) => row[field] !== sent[i]);
      render();
    } catch (ex) {
      showError(ex.message);
    } finally {
      row.saving = false;
    }
  }

  async function saveAll() {
    for (const row of rows.filter((r) => r.dirty)) await saveRow(row);
  }

  addRowBtn.addEventListener("click", addRow);
  saveAllBtn.addEventListener("click", saveAll);

  (async () => {
    try {
      const res = await fetch(API, {
        headers: authHeader(),
        credentials: "include",
      });
      if (res.status === 401 || res.status === 403) {
        window.location.href = "/login";
        return;
      }
      if (!res.ok) showError("Failed to load");
      else rows = (await res.json()).entries.map(toRow);
    } catch {
      showError("Failed to load");
    }
    render();
  })();
})();
