export async function invoke(input) {
  const { kind } = JSON.parse(input);
  // There is no filesystem path for the user's browser-managed download folder.
  if (kind === "downloads") return "[]";
  if (
    !["documents", "support", "cache", "temporary"].includes(kind) ||
    !navigator.storage?.getDirectory
  )
    throw new Error("No browser filesystem for this directory");
  const root = await navigator.storage.getDirectory();
  await root.getDirectoryHandle(kind, { create: true });
  return JSON.stringify(["opfs:/" + kind]);
}
