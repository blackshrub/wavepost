import { curl } from './sandbox';

/** The same request in five languages, with nothing to install but what each of them brings. */
export const languages: Record<string, (verb: string, path: string, body?: unknown) => string> = {
  curl,
  TypeScript: (verb, path, body) => `const answer = await fetch('${location.origin}${path}', {
  method: '${verb}',
  headers: { Authorization: \`Bearer \${KEY}\`${body === undefined ? '' : ", 'Content-Type': 'application/json'"} },${body === undefined ? '' : `
  body: JSON.stringify(${inside(body)}),`}
});
console.log(answer.status, await answer.json());`,
  Python: (verb, path, body) => `import requests

answer = requests.${verb.toLowerCase()}(
    "${location.origin}${path}",
    headers={"Authorization": f"Bearer {KEY}"},${body === undefined ? '' : `
    json=${inside(body, 4).replace(/("(?:\\.|[^"\\])*")|\b(true|false|null)\b/g, (_, word, plain) => word ?? { true: 'True', false: 'False', null: 'None' }[plain as 'true'])},`}
)
print(answer.status_code, answer.json())`,
  PHP: (verb, path, body) => `<?php
$ask = curl_init('${location.origin}${path}');
curl_setopt_array($ask, [
    CURLOPT_CUSTOMREQUEST => '${verb}',
    CURLOPT_RETURNTRANSFER => true,
    CURLOPT_HTTPHEADER => ["Authorization: Bearer $KEY"${body === undefined ? '' : ", 'Content-Type: application/json'"}],${body === undefined ? '' : `
    CURLOPT_POSTFIELDS => <<<'JSON'
${JSON.stringify(body, null, 2)}
JSON,`}
]);
echo curl_exec($ask);`,
  Go: (verb, path, body) => `package main

import (
	"fmt"
	"io"
	"net/http"${body === undefined ? '' : '\n\t"strings"'}
)

func main() {
	ask, _ := http.NewRequest("${verb}", "${location.origin}${path}", ${body === undefined ? 'nil' : `strings.NewReader(${quoted(JSON.stringify(body, null, 2))})`})
	ask.Header.Set("Authorization", "Bearer "+KEY)${body === undefined ? '' : `
	ask.Header.Set("Content-Type", "application/json")`}
	answer, err := http.DefaultClient.Do(ask)
	if err != nil {
		panic(err)
	}
	defer answer.Body.Close()
	said, _ := io.ReadAll(answer.Body)
	fmt.Println(answer.Status, string(said))
}`,
};
const inside = (body: unknown, by = 2) => JSON.stringify(body, null, 2).replaceAll('\n', `\n${' '.repeat(by)}`);
const quoted = (text: string) => (text.includes('`') ? JSON.stringify(text) : `\`${text}\``);
