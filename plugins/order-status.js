export const plugin = {
  id: "order-status",
  name: "Order status",
  about: "Answers a message such as \"order 123\" with what your shop says about that order.",
  version: "1.1.0",
  events: ["message"],
  fields: [
    {
      name: "address", label: "Address to ask", kind: "url", must: true,
      about: "Such as https://shop.example/status/{number}. Its answer is a plain text for the customer.",
    },
    { name: "word", label: "Word before the number", kind: "text", about: "\"order\" when you leave this empty" },
    { name: "token", label: "Token", kind: "secret", about: "Sent as Authorization: Bearer" },
    { name: "unknown", label: "Answer when there is no such order", kind: "text" },
  ],
};

export async function on({ data }, wavepost) {
  if (data.is_from_me || !data.body) return;
  const { address, word = "order", token, unknown } = wavepost.settings;
  const plain = word.replace(/[^\p{L}\p{N} ]/gu, "");
  const number = new RegExp(`(?:^|\\s)${plain}\\s*#?(\\d+)`, "iu").exec(data.body)?.[1];
  if (!number) return;

  const headers = token ? { Authorization: `Bearer ${token}` } : {};
  // The customer's number goes along, so that your shop can check whose order it is.
  headers["X-Customer"] = data.from;
  const answer = await wavepost.fetch(address.replaceAll("{number}", number), { headers });
  if (!answer.ok && answer.status !== 404) throw new Error(`The shop answered with ${answer.status}.`);
  const text = answer.ok ? answer.body.trim() : unknown;
  if (text) await wavepost.call("messages.send_text", { to: data.chat_id, text });
}
