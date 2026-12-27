package si.nejcgalof.crkovnik

import android.content.res.Configuration
import android.graphics.Color
import android.os.Bundle
import android.view.View
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat

class MainActivity : TauriActivity() {
  private lateinit var content: View

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
    content = findViewById(android.R.id.content)
    // Android riše aplikacijo tudi pod vrstico stanja in tipkovnico; zaslon
    // zato odmaknemo od vsega, kar bi ga prekrilo.
    ViewCompat.setOnApplyWindowInsetsListener(content) { view, insets ->
      val covered = insets.getInsets(
        WindowInsetsCompat.Type.systemBars() or
          WindowInsetsCompat.Type.displayCutout() or
          WindowInsetsCompat.Type.ime()
      )
      view.setPadding(covered.left, covered.top, covered.right, covered.bottom)
      WindowInsetsCompat.CONSUMED
    }
    paint(resources.configuration)
  }

  override fun onConfigurationChanged(newConfig: Configuration) {
    super.onConfigurationChanged(newConfig)
    enableEdgeToEdge()
    paint(newConfig)
  }

  /** Rob ima isto barvo kot `--bg` v crates/ui/style.css. */
  private fun paint(config: Configuration) {
    val night = config.uiMode and Configuration.UI_MODE_NIGHT_MASK
    val dark = night == Configuration.UI_MODE_NIGHT_YES
    content.setBackgroundColor(Color.parseColor(if (dark) "#111923" else "#E9EDF2"))
  }
}
