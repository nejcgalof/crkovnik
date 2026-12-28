package si.nejcgalof.crkovnik

import android.app.Activity
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.content.SharedPreferences
import androidx.core.app.NotificationCompat
import androidx.work.Constraints
import androidx.work.ExistingPeriodicWorkPolicy
import androidx.work.NetworkType
import androidx.work.PeriodicWorkRequest
import androidx.work.WorkManager
import androidx.work.Worker
import androidx.work.WorkerParameters
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.io.IOException
import java.util.concurrent.TimeUnit
import org.json.JSONObject

/*
 * Vabila v skupine brez potisnih sporočil: telefon jih preveri približno
 * enkrat na uro, aplikacija pa ob vsakem odprtju.
 */

private const val TAG = "invites"
private const val CHANNEL = "vabila"
private const val NOTIFICATION_ID = 3000

private fun preferences(context: Context): SharedPreferences =
  context.getSharedPreferences(TAG, Context.MODE_PRIVATE)

@InvokeArg
class InvitesArgs {
  var url: String = ""
  var token: String? = null
  var seen: List<String> = emptyList()
}

@TauriPlugin
class InvitesPlugin(private val activity: Activity) : Plugin(activity) {
  /** Brez žetona se preverjanje izklopi. */
  @Command
  fun watch(invoke: Invoke) {
    val args = invoke.parseArgs(InvitesArgs::class.java)
    preferences(activity).edit()
      .putString("url", args.url)
      .putString("token", args.token)
      .putStringSet("seen", args.seen.toSet())
      .apply()
    val work = WorkManager.getInstance(activity)
    if (args.token == null) {
      work.cancelUniqueWork(TAG)
    } else {
      val request = PeriodicWorkRequest.Builder(InvitesWorker::class.java, 1, TimeUnit.HOURS)
        .setInitialDelay(1, TimeUnit.HOURS)
        .setConstraints(Constraints.Builder().setRequiredNetworkType(NetworkType.CONNECTED).build())
        .build()
      work.enqueueUniquePeriodicWork(TAG, ExistingPeriodicWorkPolicy.KEEP, request)
    }
    // Aplikacija je odprta in vabila že kaže.
    activity.getSystemService(NotificationManager::class.java).cancel(NOTIFICATION_ID)
    invoke.resolve()
  }

  override fun onNewIntent(intent: Intent) {
    activity.intent = intent
  }

  @Command
  fun takeLink(invoke: Invoke) {
    val intent = activity.intent
    val reply = JSObject()
    // Ob vrnitvi s seznama nedavnih aplikacij Android ponovi staro povezavo.
    val repeated = intent.flags and Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY != 0
    if (intent.action == Intent.ACTION_VIEW && !repeated) {
      reply.put("code", intent.data?.lastPathSegment)
    }
    activity.intent = Intent(activity, MainActivity::class.java)
    invoke.resolve(reply)
  }
}

class InvitesWorker(context: Context, parameters: WorkerParameters) : Worker(context, parameters) {
  override fun doWork(): Result {
    val saved = preferences(applicationContext)
    val token = saved.getString("token", null) ?: return Result.success()
    val inbox = try {
      fetchJson(saved.getString("url", "") + "/v1/inbox", token) {
        saved.edit().remove("token").apply()
      }
    } catch (e: IOException) {
      // Čez eno uro pride na vrsto spet.
      return Result.success()
    } ?: return Result.success()

    val invites = inbox.getJSONArray("invites")
      .let { list -> (0 until list.length()).map(list::getJSONObject) }
    val seen = saved.getStringSet("seen", emptySet()).orEmpty()
    saved.edit().putStringSet("seen", invites.map { it.getString("group_id") }.toSet()).apply()
    val fresh = invites.filter { it.getString("group_id") !in seen }
    if (fresh.isNotEmpty()) show(fresh)
    return Result.success()
  }

  private fun show(invites: List<JSONObject>) {
    val text = invites.joinToString("\n") {
      "${it.getString("invited_by")} te vabi v skupino »${it.getString("group_name")}«."
    }
    val manager = applicationContext.getSystemService(NotificationManager::class.java)
    manager.createNotificationChannel(
      NotificationChannel(CHANNEL, "Vabila v skupine", NotificationManager.IMPORTANCE_DEFAULT)
    )
    val open = PendingIntent.getActivity(
      applicationContext,
      0,
      Intent(applicationContext, MainActivity::class.java),
      PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
    )
    manager.notify(
      NOTIFICATION_ID,
      NotificationCompat.Builder(applicationContext, CHANNEL)
        .setSmallIcon(R.drawable.ic_notification)
        .setContentTitle("Vabilo v skupino")
        .setContentText(text.lineSequence().first())
        .setStyle(NotificationCompat.BigTextStyle().bigText(text))
        .setContentIntent(open)
        .setAutoCancel(true)
        .build(),
    )
  }
}
