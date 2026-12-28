// Writes the messages of WavePost into this sheet, and lets WavePost read a tab of it.
// Set it up: https://wavepost.dev/docs/google-sheets. KEY is the secret of your webhook.
const KEY = "...";
const TAB = "Messages";
const HEAD = ["Time", "Direction", "Name", "Phone", "Chat", "Type", "Text", "File", "Number", "Id"];

function doPost(e) {
  let said;
  try {
    const asked = JSON.parse(e.postData.contents);
    if (!KEY || asked.key !== KEY) throw new Error("The key is wrong. KEY in the script and the secret of the webhook must be the same.");
    said = "read" in asked ? read(String(asked.read)) : write(asked.rows || []);
  } catch (error) {
    said = { ok: false, error: error.message };
  }
  return ContentService.createTextOutput(JSON.stringify(said)).setMimeType(ContentService.MimeType.JSON);
}

function doGet() {
  return ContentService.createTextOutput("This sheet is ready for the messages of WavePost.");
}

function write(rows) {
  if (!rows.length) return { ok: true };
  const lock = LockService.getScriptLock();
  lock.waitLock(10000);
  try {
    const sheet = SpreadsheetApp.getActiveSpreadsheet().getSheetByName(TAB) || start();
    // The first line says where each field goes, so columns can be moved and others added.
    const head = sheet.getRange(1, 1, 1, sheet.getLastColumn()).getValues()[0].map((name) => String(name).toLowerCase());
    const last = sheet.getLastRow();
    const seen = new Set();
    if (head.includes("id") && last > 1) {
      const from = Math.max(2, last - 499);
      sheet.getRange(from, head.indexOf("id") + 1, last - from + 1, 1).getValues().forEach(([id]) => seen.add(String(id)));
    }
    const fresh = rows.filter((row) => !seen.has(row.id));
    if (fresh.length) {
      const cells = fresh.map((row) => head.map((name) => (name === "time" ? new Date(row.time) : text(row[name]))));
      const room = sheet.getMaxRows();
      if (last + cells.length > room) sheet.insertRowsAfter(room, cells.length + 500);
      sheet.getRange(last + 1, 1, cells.length, head.length).setValues(cells);
      SpreadsheetApp.flush();
    }
    return { ok: true };
  } finally {
    lock.releaseLock();
  }
}

function start() {
  const sheet = SpreadsheetApp.getActiveSpreadsheet().insertSheet(TAB);
  sheet.getRange(1, 1, 1, HEAD.length).setValues([HEAD]).setFontWeight("bold");
  sheet.setFrozenRows(1);
  sheet.getRange("A2:A").setNumberFormat("yyyy-mm-dd hh:mm:ss");
  return sheet;
}

// The ' in front is not shown. It keeps "=1+1" from being worked out and "+447700900123" as it is.
function text(value) {
  return value ? "'" + String(value).slice(0, 49000) : "";
}

function read(tab) {
  const sheet = SpreadsheetApp.getActiveSpreadsheet().getSheetByName(tab);
  if (!sheet) throw new Error('There is no tab "' + tab + '" in this sheet.');
  return { ok: true, values: sheet.getDataRange().getDisplayValues() };
}
