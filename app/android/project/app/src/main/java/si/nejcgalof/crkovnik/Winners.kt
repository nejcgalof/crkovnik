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
import androidx.work.ExistingPeriodicWorkPolicy
import androidx.work.ExistingWorkPolicy
import androidx.work.NetworkType
import androidx.work.OneTimeWorkRequest
import androidx.work.PeriodicWorkRequest
import androidx.work.WorkManager
import androidx.work.Worker
import androidx.work.WorkerParameters
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.Plugin
import java.io.IOException
import java.time.Duration
import java.time.LocalTime
import java.time.ZoneId
import java.time.ZonedDateTime
import java.util.concurrent.TimeUnit

/*
 * Jutranje obvestilo o zmagovalcih brez potisnih sporočil. Izid je znan ob
 * polnoči. Telefon ga prevzame ob prvem urnem preverjanju, ob 8.00 pa ga le še
 * pokaže.
 *
 * Alarm lahko izgine ob posodobitvi ali ponovnem zagonu, prevzem pa ponoči
 * zamudi. Zato vsak stik z aplikacijo (urno preverjanje, odprtje, zagon
 * telefona, posodobitev) nadoknadi, kar manjka.
 */

private val ZONE: ZoneId = ZoneId.of("Europe/Ljubljana")
private val SHOW_AT: LocalTime = LocalTime.of(8, 0)
private const val TAG = "winners"
private const val CHANNEL = "zmagovalci"
private const val NOTIFICATION_ID = 2000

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
      val hourly = PeriodicWorkRequest.Builder(WinnersWorker::class.java, 1, TimeUnit.HOURS)
        .addTag(TAG)
        .setConstraints(online())
        .build()
      WorkManager.getInstance(activity)
        .enqueueUniquePeriodicWork(TAG, ExistingPeriodicWorkPolicy.KEEP, hourly)
      checkNow(activity)
    }
    invoke.resolve()
  }
}

private fun online(): Constraints =
  Constraints.Builder().setRequiredNetworkType(NetworkType.CONNECTED).build()

private fun checkNow(context: Context) {
  val request = OneTimeWorkRequest.Builder(WinnersWorker::class.java)
    .addTag(TAG)
    .setConstraints(online())
    .build()
  WorkManager.getInstance(context)
    .enqueueUniqueWork("$TAG-now", ExistingWorkPolicy.REPLACE, request)
}

private fun today(): String = ZonedDateTime.now(ZONE).toLocalDate().toString()

class WinnersWorker(context: Context, parameters: WorkerParameters) : Worker(context, parameters) {
  override fun doWork(): Result {
    val saved = preferences(applicationContext)
    val token = saved.getString("token", null) ?: return Result.success()
    // Alarm mora biti nastavljen tudi, če prevzem zdaj ne uspe.
    setAlarms(applicationContext)
    val today = today()
    if (saved.getString("checked", null) != today) {
      val announcement = try {
        fetchJson(saved.getString("url", "") + "/v1/winners", token) {
          saved.edit().remove("token").apply()
        }
      } catch (e: IOException) {
        return Result.retry()
      } ?: return Result.success()
      val lines = announcement.getJSONArray("lines")
      saved.edit()
        .putString("checked", today)
        .putString("title", announcement.getString("title"))
        .putString("text", (0 until lines.length()).joinToString("\n") { lines.getString(it) })
        .apply()
    }
    if (!LocalTime.now(ZONE).isBefore(SHOW_AT)) show(applicationContext)
    return Result.success()
  }
}

/**
 * Naslednji 8.00. Točnega časa Android brez posebnega dovoljenja ne obljubi.
 * Prvi alarm pride v desetih minutah, a ne, če telefon globoko spi; drugi pride
 * tudi takrat, vendar lahko zamudi do ene ure. Kateri je prvi, tisti obvesti.
 */
private fun setAlarms(context: Context) {
  val now = ZonedDateTime.now(ZONE)
  val morning = now.with(SHOW_AT)
  val at = (if (now.isBefore(morning)) morning else morning.plusDays(1)).toInstant().toEpochMilli()
  val alarms = context.getSystemService(AlarmManager::class.java)
  val window = Duration.ofMinutes(10).toMillis()
  alarms.setWindow(AlarmManager.RTC_WAKEUP, at, window, alarmIntent(context, 1))
  alarms.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, at, alarmIntent(context, 2))
}

private fun alarmIntent(context: Context, code: Int): PendingIntent = PendingIntent.getBroadcast(
  context,
  code,
  Intent(context, WinnersReceiver::class.java),
  PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
)

/** Prejme jutranji alarm, zagon telefona in posodobitev aplikacije. */
class WinnersReceiver : BroadcastReceiver() {
  override fun onReceive(context: Context, intent: Intent) {
    val saved = preferences(context)
    if (saved.getString("token", null) == null) return
    setAlarms(context)
    if (saved.getString("checked", null) != today()) {
      checkNow(context)
    } else if (!LocalTime.now(ZONE).isBefore(SHOW_AT)) {
      show(context)
    }
  }
}

/** Današnji izid pokaže samo enkrat. */
private fun show(context: Context) {
  val saved = preferences(context)
  // Igralec je obvestila lahko izklopil, ko je bilo to že pripravljeno.
  if (saved.getString("token", null) == null) return
  val text = saved.getString("text", null).orEmpty()
  val today = today()
  if (text.isEmpty() || saved.getString("shown", null) == today) return
  saved.edit().putString("shown", today).apply()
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
