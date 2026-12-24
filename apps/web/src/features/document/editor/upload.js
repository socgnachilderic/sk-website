// Images for the block editor: the file chosen in the editor's hidden field,
// sent as it is to the server, which answers the image it kept as JSON.

/** Opens the file chooser of `input`, emptied so the same file counts again. */
export function pickImage(input) {
  input.value = "";
  input.click();
}

/**
 * Sends the file chosen in `input` to `address`, with its name; answers the
 * server's JSON, or `null` without a file. A refusal throws the answer's status.
 */
export async function sendImage(input, address) {
  const file = input.files?.[0];
  if (!file) return null;
  const name = encodeURIComponent(file.name);
  const response = await fetch(`${address}?name=${name}`, {
    method: "POST",
    credentials: "same-origin",
    headers: { "content-type": file.type || "application/octet-stream" },
    body: file,
  });
  if (!response.ok) throw String(response.status);
  return await response.text();
}
