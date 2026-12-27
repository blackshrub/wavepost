export const plugin = {
  id: "away-calendar",
  name: "Away calendar",
  about: "Answers people who write on a day you are closed, once a day each.",
  version: "1.0.0",
  events: ["message"],
  fields: [
    { name: "open", label: "Open on", kind: "text", must: true, about: "Such as mon, tue, wed, thu, fri" },
    { name: "closed", label: "Closed dates", kind: "text", about: "Such as 2027-01-01, 2027-03-10" },
    { name: "zone", label: "Time zone", kind: "text", must: true, about: "Such as Asia/Jakarta" },
    { name: "text", label: "Answer", kind: "text", must: true },
  ],
};

const DAYS = ["sun", "mon", "tue", "wed", "thu", "fri", "sat"];
const list = (text = "") => text.toLowerCase().split(/[\s,]+/);

export async function on({ data }, wigwag) {
  // Only people, and never what was written on your own phone.
  if (data.is_from_me || /@(g\.us|newsletter|broadcast)$/.test(data.chat_id)) return;
  const { open, closed, zone, text } = wigwag.settings;
  const today = (await wigwag.time(zone)).slice(0, 10);
  const day = DAYS[new Date(`${today}T12:00:00Z`).getUTCDay()];
  if (list(open).includes(day) && !list(closed).includes(today)) return;

  const kept = await wigwag.kept("told");
  const told = kept?.today === today ? kept : { today, chats: [] };
  if (told.chats.includes(data.chat_id)) return;
  await wigwag.call("messages.send_text", { to: data.chat_id, text });
  told.chats.push(data.chat_id);
  await wigwag.keep("told", told);
}
