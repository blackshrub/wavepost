// Whole jobs in everyday words. The home page runs them, and the console opens each step with its request filled in.
export interface Step { op: string; note: string; body: object }
export interface Job { id: string; title: string; what: string; press: string; after: string; steps: Step[] }

const ANA = '6281200000001';
export const jobs: Job[] = [
  {
    id: 'ready', title: 'Tell a customer the order is ready', press: 'Send it to Ana',
    what: 'Your shop, till or website sends one request when the order is done. The customer reads it in WhatsApp and can simply answer.',
    after: 'Ana got it, read it and answered. Your server is told about each step.',
    steps: [{ op: 'messages_send_text', note: 'Send the notice', body: { to: ANA, text: 'Hi Ana, your order 1042 is ready. We are open until 18:00.' } }],
  },
  {
    id: 'table', title: 'Remind everybody in a spreadsheet', press: 'Remind three people',
    what: 'Paste the table. Every column can stand in the text, so each person reads their own name and time. There is a pause between two people, and you see who read it.',
    after: 'Each person got their own words. Ana answered, Citra has not opened hers yet.',
    steps: [{ op: 'blasts_create', note: 'Send the reminders', body: { name: 'Appointments of tomorrow', content: { type: 'text', text: 'Hi {{name}}, we see you tomorrow at {{time}}. Does that still suit you?' }, csv: `phone,name,time\n${ANA},Ana,10:00\n6281200000002,Ben,11:30\n6281200000100,Citra,14:00`, interval_seconds: 1 } }],
  },
  {
    id: 'question', title: 'Answer the question that everybody asks', press: 'Ask as Ana',
    what: 'Choose the words and write the answer once. It goes out within seconds, also at three in the morning.',
    after: 'Nobody had to pick up a phone for that.',
    steps: [
      { op: 'rules_create', note: 'Write the answer once', body: { name: 'Opening hours', words: ['open', 'hours'], reply: { type: 'text', text: 'Hi {{name}}! We are open every day from 9:00 to 18:00.' } } },
      { op: 'messages_practice', note: 'Ask as Ana', body: { from: ANA, name: 'Ana', content: { type: 'text', text: 'Are you open on Sunday?' } } },
    ],
  },
  {
    id: 'bot', title: 'Let a bot help first, and a person after that', press: 'Write to the bot as Ana',
    what: 'A bot takes the first questions: your own, or one from OpenAI, Dify, n8n or Typebot. When somebody asks for a person, it stops and your team goes on in the same chat.',
    after: 'The bot is quiet in this chat now, and your team sees that Ana waits.',
    steps: [
      { op: 'bots_create', note: 'Switch the practice bot on', body: { name: 'First help', service: { type: 'practice' } } },
      { op: 'messages_practice', note: 'Write to it as Ana', body: { from: ANA, name: 'Ana', content: { type: 'text', text: 'Hello, I have a question' } } },
      { op: 'messages_practice', note: 'Ask for a person', body: { from: ANA, name: 'Ana', content: { type: 'text', text: 'person' } } },
    ],
  },
  {
    id: 'website', title: 'Send a message when your website gets an order', press: 'Pretend an order came in',
    what: 'You get an address to paste into WooCommerce, Shopify or a form. What the shop sends there becomes a WhatsApp message, without a line of code.',
    after: 'The shop called the address, and the message went out with the name and the number of the order.',
    steps: [
      { op: 'incoming_create', note: 'Get the address', body: { name: 'New orders', to: '{{phone}}', content: { type: 'text', text: 'Thank you {{name}}! Order {{number}} is with us, and we write when it leaves.' } } },
      { op: 'incoming_test', note: 'Pretend an order came in', body: { fields: { phone: ANA, name: 'Ana', number: 1042 } } },
    ],
  },
  {
    id: 'team', title: 'Answer customers with the whole team', press: 'Write to the shop as Ana',
    what: 'One number, and everybody signs in on their own computer or phone. You see who answers whom, and nobody passes a phone around.',
    after: 'It is in the inbox. Open the dashboard and answer Ana there.',
    steps: [{ op: 'messages_practice', note: 'Write to the shop as Ana', body: { from: ANA, name: 'Ana', content: { type: 'text', text: 'Hi, can I still change my order?' } } }],
  },
];
