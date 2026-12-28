package si.nejcgalof.crkovnik

import java.io.IOException
import java.net.HttpURLConnection
import java.net.URL
import org.json.JSONObject

/**
 * Zahtevek na strežnik iz ozadja. `null` pomeni, da odgovora nima smisla
 * čakati; `onSignedOut` pove, da je račun izbrisan ali na drugem telefonu.
 */
internal fun fetchJson(url: String, token: String, onSignedOut: () -> Unit): JSONObject? {
  val connection = URL(url).openConnection() as HttpURLConnection
  try {
    connection.connectTimeout = 15_000
    connection.readTimeout = 15_000
    connection.setRequestProperty("Authorization", "Bearer $token")
    return when (val status = connection.responseCode) {
      200 -> JSONObject(connection.inputStream.bufferedReader().use { it.readText() })
      401 -> {
        onSignedOut()
        null
      }
      in 500..599 -> throw IOException("strežnik: $status")
      else -> null
    }
  } finally {
    connection.disconnect()
  }
}
