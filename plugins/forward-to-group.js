export const plugin = {
  id: "forward-to-group",
  name: "Forward to a group",
  about: "Copies messages that hold one of your words to a group.",
  version: "1.0.0",
  events: ["message"],
  fields: [
    { name: "words", label: "Words", kind: "text", must: true, about: "Such as refund, broken, complaint" },
    { name: "group", label: "Group", kind: "text", must: true, about: "Its address, which ends in @g.us" },
    { name: "groups_too", label: "Also from other groups", kind: "yes_no" },
  ],
};

export async function on({ data }, wigwag) {
  const { words, group, groups_too } = wigwag.settings;
  // What is written in the group itself would go round in a circle.
  if (data.is_from_me || !data.body || data.chat_id === group) return;
  if (data.chat_id.endsWith("@g.us") && !groups_too) return;

  const body = data.body.toLowerCase();
  const wanted = words.toLowerCase().split(",").map((word) => word.trim()).filter(Boolean);
  if (!wanted.some((word) => body.includes(word))) return;

  const number = data.from.split("@")[0];
  const who = data.sender_display_name || number;
  await wigwag.call("messages.send_text", { to: group, text: `${who} (${number}):\n${data.body}` });
}
