export function invoke({ kind }: { kind: string }): string[] {
  if (
    !["documents", "support", "cache", "temporary", "downloads"].includes(kind)
  )
    throw Error("Unsupported directory");
  const path = wx.env.USER_DATA_PATH + "/" + kind;
  const fs = wx.getFileSystemManager();
  try {
    fs.accessSync(path);
  } catch {
    fs.mkdirSync(path, true);
  }
  return [path];
}
