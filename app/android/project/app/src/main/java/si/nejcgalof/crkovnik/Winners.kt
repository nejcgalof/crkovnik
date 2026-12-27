package si.nejcgalof.crkovnik

import android.app.Activity
import android.app.AlarmManager
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.SharedPreferences
import androidx.core.app.NotificationCompat
import androidx.work.Constraints
import androidx.work.ExistingWorkPolicy
import androidx.work.NetworkType
import androidx.work.OneTimeWorkRequest
import androidx.work.WorkManager
import androidx.work.Worker
import androidx.work.WorkerParameters
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.Plugin
import java.io.IOException
import java.net.HttpURLConnection
import java.net.URL
import java.time.Duration
import java.time.LocalTime
import java.time.ZoneId
import java.time.ZonedDateTime
import java.util.concurrent.TimeUnit
import org.json.JSONObject

/*
 * Jutranje obvestilo o zmagovalcih brez potisnih sporočil. Izid je znan ob
 * polnoči, zato ga telefon prevzame ponoči, ko mu ustreza, ob 8.00 pa ga le še
 * pokaže. Če mu ponoči ne uspe, ga pokaže takoj, ko ga dobi.
 */

private val ZONE: ZoneId = ZoneId.of("Europe/Ljubljana")
private val FETCH_AT: LocalTime = LocalTime.of(0, 10)
private val SHOW_AT: LocalTime = LocalTime.of(8, 0)
private const val TAG = "winners"
private const val CHANNEL = "zmagovalci"
private const val NOTIFICATION_ID = 2000
private const val MAX_ATTEMPTS = 8

private fun preferences(context: Context): SharedPreferences =
  context.getSharedPreferences(TAG, Context.MODE_PRIVATE)

@InvokeArg
class WatchArgs {
  var url: String = ""
  var token: String? = null
}

@TauriPlugin
class WinnersPlugin(private val activity: Activity) : Plugin(activity) {
  /** Brez žetona se obvestila izklopijo. */
  @Command
  fun watch(invoke: Invoke) {
    val args = invoke.parseArgs(WatchArgs::class.java)
    preferences(activity).edit()
      .putString("url", args.url)
      .putString("token", args.token)
      .apply()
    if (args.token == null) {
      WorkManager.getInstance(activity).cancelAllWorkByTag(TAG)
    } else {
      planFetch(activity)
    }
    invoke.resolve()
  }
}

/** Vsaka noč ima svoje ime, zato ponovni klic že načrtovanega ne podvoji. */
private fun planFetch(context: Context) {
  val now = ZonedDateTime.now(ZONE)
  val next = now.toLocalDate().plusDays(1).atTime(FETCH_AT).atZone(ZONE)
  val request = OneTimeWorkRequest.Builder(WinnersWorker::class.java)
    .addTag(TAG)
    .setInitialDelay(Duration.between(now, next).toMillis(), TimeUnit.MILLISECONDS)
    .setConstraints(Constraints.Builder().setRequiredNetworkType(NetworkType.CONNECTED).build())
    .build()
  WorkManager.getInstance(context)
    .enqueueUniqueWork("$TAG-${next.toLocalDate()}", ExistingWorkPolicy.KEEP, request)
}

class WinnersWorker(context: Context, parameters: WorkerParameters) : Worker(context, parameters) {
  override fun doWork(): Result {
    val saved = preferences(applicationContext)
    val token = saved.getString("token", null) ?: return Result.success()
    planFetch(applicationContext)
    val announcement = try {
      fetch(saved.getString("url", "") + "/v1/winners", token)
    } catch (e: IOException) {
      return if (runAttemptCount < MAX_ATTEMPTS) Result.retry() else Result.failure()
    } ?: return Result.success()

    val date = announcement.getString("date")
    val lines = announcement.getJSONArray("lines")
    if (saved.getString("announced", null) == date || lines.length() == 0) return Result.success()
    val text = (0 until lines.length()).joinToString("\n") { lines.getString(it) }
    saved.edit()
      .putString("announced", date)
      .putString("title", announcement.getString("title"))
      .putString("text", text)
      .apply()

    val now = ZonedDateTime.now(ZONE)
    val morning = now.with(SHOW_AT)
    if (now.isBefore(morning)) showAt(morning) else show(applicationContext)
    return Result.success()
  }

  /** `null` pomeni, da prijava ne velja več ali da odgovora nima smisla čakati. */
  private fun fetch(url: String, token: String): JSONObject? {
    val connection = URL(url).openConnection() as HttpURLConnection
    try {
      connection.connectTimeout = 15_000
      connection.readTimeout = 15_000
      connection.setRequestProperty("Authorization", "Bearer $token")
      return when (val status = connection.responseCode) {
        200 -> JSONObject(connection.inputStream.bufferedReader().use { it.readText() })
        401 -> {
          // Račun je izbrisan ali prenesen na drug telefon.
          preferences(applicationContext).edit().remove("token").apply()
          null
        }
        in 500..599 -> throw IOException("strežnik: $status")
        else -> null
      }
    } finally {
      connection.disconnect()
    }
  }

  /**
   * Točnega časa Android brez posebnega dovoljenja ne obljubi. Prvi alarm pride
   * v desetih minutah, a ne, če telefon globoko spi; drugi pride tudi takrat,
   * vendar lahko zamudi do ene ure. Kateri je prvi, tisti obvesti.
   */
  private fun showAt(time: ZonedDateTime) {
    val alarms = applicationContext.getSystemService(AlarmManager::class.java)
    val at = time.toInstant().toEpochMilli()
    val window = Duration.ofMinutes(10).toMillis()
    alarms.setWindow(AlarmManager.RTC_WAKEUP, at, window, alarmIntent(1))
    alarms.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, at, alarmIntent(2))
  }

  private fun alarmIntent(code: Int): PendingIntent = PendingIntent.getBroadcast(
    applicationContext,
    code,
    Intent(applicationContext, WinnersReceiver::class.java),
    PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
  )
}

class WinnersReceiver : BroadcastReceiver() {
  override fun onReceive(context: Context, intent: Intent) = show(context)
}

private fun show(context: Context) {
  val saved = preferences(context)
  // Igralec je obvestila lahko izklopil, ko je bilo to že pripravljeno.
  if (saved.getString("token", null) == null) return
  val text = saved.getString("text", null) ?: return
  val date = saved.getString("announced", null)
  if (saved.getString("shown", null) == date) return
  saved.edit().putString("shown", date).apply()
  val manager = context.getSystemService(NotificationManager::class.java)
  manager.createNotificationChannel(
    NotificationChannel(CHANNEL, "Zmagovalci dneva in tedna", NotificationManager.IMPORTANCE_DEFAULT)
  )
  val open = PendingIntent.getActivity(
    context,
    0,
    Intent(context, MainActivity::class.java),
    PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
  )
  manager.notify(
    NOTIFICATION_ID,
    NotificationCompat.Builder(context, CHANNEL)
      .setSmallIcon(R.drawable.ic_notification)
      .setContentTitle(saved.getString("title", null))
      .setContentText(text.lineSequence().first())
      .setStyle(NotificationCompat.BigTextStyle().bigText(text))
      .setContentIntent(open)
      .setAutoCancel(true)
      .build(),
  )
}
