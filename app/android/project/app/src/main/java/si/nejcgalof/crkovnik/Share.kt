package si.nejcgalof.crkovnik

import android.app.Activity
import android.content.Intent
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.Plugin

@InvokeArg
class ShareArgs {
  var text: String = ""
}

/** Sistemska izbira aplikacije za pošiljanje; spletni pogled je na Androidu nima. */
@TauriPlugin
class SharePlugin(private val activity: Activity) : Plugin(activity) {
  @Command
  fun share(invoke: Invoke) {
    val message = Intent(Intent.ACTION_SEND)
      .setType("text/plain")
      .putExtra(Intent.EXTRA_TEXT, invoke.parseArgs(ShareArgs::class.java).text)
    activity.startActivity(Intent.createChooser(message, null))
    invoke.resolve()
  }
}
