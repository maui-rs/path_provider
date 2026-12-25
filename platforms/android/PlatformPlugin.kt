package rs.maui.path_provider

import android.app.Activity
import android.content.*
import org.json.*
import rs.maui.generated.MauiPluginHost

object PlatformPlugin {
    fun attach() {
        MauiPluginHost.register("path_provider") { activity, _, args, finish ->
            invoke(activity, args.getJSONObject(0), finish)
        }
    }

    fun detach() {}

    private fun invoke(a: Activity, r: JSONObject, done: (Any?, String?) -> Unit) {
        val dirs =
            when (r.getString("kind")) {
                "documents" -> listOf(a.getDir("documents", Context.MODE_PRIVATE))
                "support" -> listOf(a.filesDir)
                "cache",
                "temporary" -> listOf(a.cacheDir)
                "downloads" ->
                    listOfNotNull(a.getExternalFilesDir(android.os.Environment.DIRECTORY_DOWNLOADS))
                "external" -> listOfNotNull(a.getExternalFilesDir(null))
                "externalFiles" -> {
                    val type =
                        when (val name = r.opt("arg") as? String) {
                            "dcim" -> "DCIM"
                            "downloads" -> "Download"
                            else -> name?.replaceFirstChar { it.uppercase() }
                        }
                    a.getExternalFilesDirs(type).filterNotNull()
                }
                "externalCache" -> a.externalCacheDirs.filterNotNull()
                else -> error("Unsupported directory")
            }
        done(JSONArray(dirs.map { it.absolutePath }), null)
    }
}
