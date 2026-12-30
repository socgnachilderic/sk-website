// Files sent from a page: the one chosen in a hidden field goes to the server
// as it is, and what it answers comes back as text.

/** Opens the file chooser of `input`, emptied so the same file counts again. */
export function pickFile(input) {
  input.value = "";
  input.click();
}

/**
 * Sends the file chosen in `input` to `address`, with its name, as `type` or
 * as what the browser takes it for; answers the server's text, or `null`
 * without a file. A refusal throws the answer's status; a file over `heaviest`
 * bytes is refused before it leaves.
 */
export async function sendFile(input, address, type, heaviest) {
  const file = input.files?.[0];
  if (!file) return null;
  if (file.size > heaviest) throw "413";
  const url = new URL(address, location.href);
  url.searchParams.set("name", file.name);
  const response = await fetch(url, {
    method: "POST",
    credentials: "same-origin",
    headers: { "content-type": type || file.type || "application/octet-stream" },
    body: file,
  });
  if (!response.ok) throw String(response.status);
  return await response.text();
}
