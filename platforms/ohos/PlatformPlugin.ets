import { common } from '@kit.AbilityKit'
import { UIContext } from '@kit.ArkUI'
import { fileIo as fs } from '@kit.CoreFileKit'
interface Query { kind: string; arg?: string }
export async function invoke(method: string, args: Object[], context: common.UIAbilityContext, ui: UIContext): Promise<Object | null> {
  const r = args[0] as Query
  let path = context.filesDir
  switch (r.kind) {
    case 'documents': path += '/documents'; break
    case 'downloads': path += '/downloads'; break
    case 'temporary': path = context.tempDir; break
    case 'externalCache':
    case 'cache': path = context.cacheDir; break
    case 'support':
    case 'external': break
    case 'externalFiles': if (r.arg) path += '/' + r.arg; break
    default: throw new Error('Unsupported directory')
  }
  if (!(await fs.access(path))) await fs.mkdir(path, true)
  return [path]
}
