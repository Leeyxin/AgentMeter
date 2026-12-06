package dev.agentmeter.app.widget

import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.Context
import android.content.Intent
import android.widget.RemoteViews
import dev.agentmeter.app.MainActivity
import dev.agentmeter.app.R
import org.json.JSONObject
import java.net.HttpURLConnection
import java.net.URL
import kotlin.concurrent.thread

/**
 * Native Android Home Screen Widget for AgentMeter.
 * Polls the paired desktop LAN/Tailscale sync endpoint directly in the background
 * and displays live Antigravity (AGY) & Codex (CDX) remaining quota + active status.
 */
class AgentMeterWidgetProvider : AppWidgetProvider() {

    override fun onUpdate(
        context: Context,
        appWidgetManager: AppWidgetManager,
        appWidgetIds: IntArray
    ) {
        val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
        val endpoint = prefs.getString(KEY_ENDPOINT, null)
        val token = prefs.getString(KEY_TOKEN, null)

        for (widgetId in appWidgetIds) {
            if (endpoint.isNullOrBlank() || token.isNullOrBlank()) {
                renderState(
                    context,
                    appWidgetManager,
                    widgetId,
                    summary = "Tap to pair desktop node",
                    subtitle = "LAN / Tailscale Ready"
                )
                continue
            }

            thread(start = true) {
                try {
                    val conn = (URL("${endpoint.trimEnd('/')}/api/v1/snapshot").openConnection() as HttpURLConnection).apply {
                        requestMethod = "GET"
                        connectTimeout = 4000
                        readTimeout = 5000
                        setRequestProperty("Authorization", "Bearer $token")
                    }
                    if (conn.responseCode == 200) {
                        val body = conn.inputStream.bufferedReader().use { it.readText() }
                        val json = JSONObject(body)
                        val summary = json.optString("tray_summary_text", "Online")
                        val host = json.optJSONObject("node")?.optString("hostname", "Desktop") ?: "Desktop"
                        val tokens = json.optJSONObject("total_today_tokens")?.optLong("total_tokens", 0L) ?: 0L
                        val cost = json.optJSONObject("total_today_tokens")?.optDouble("estimated_cost_usd", 0.0) ?: 0.0
                        val subtitle = "$host · ${formatCompactTokens(tokens)} tok · $${"%.2f".format(cost)}"
                        renderState(context, appWidgetManager, widgetId, summary, subtitle)
                    } else {
                        renderState(context, appWidgetManager, widgetId, "Auth / Sync Error", "HTTP ${conn.responseCode}")
                    }
                } catch (e: Exception) {
                    renderState(context, appWidgetManager, widgetId, "Desktop Offline", "Check LAN / Tailscale")
                }
            }
        }
    }

    private fun renderState(
        context: Context,
        manager: AppWidgetManager,
        widgetId: Int,
        summary: String,
        subtitle: String
    ) {
        val views = RemoteViews(context.packageName, R.layout.widget_agentmeter)
        views.setTextViewText(R.id.widget_summary, summary)
        views.setTextViewText(R.id.widget_subtitle, subtitle)

        val launchIntent = Intent(context, MainActivity::class.java)
        val pending = PendingIntent.getActivity(
            context,
            0,
            launchIntent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )
        views.setOnClickPendingIntent(R.id.widget_root, pending)
        manager.updateAppWidget(widgetId, views)
    }

    private fun formatCompactTokens(tokens: Long): String = when {
        tokens >= 1_000_000L -> "${"%.1f".format(tokens / 1_000_000.0)}M"
        tokens >= 1_000L -> "${"%.1f".format(tokens / 1_000.0)}K"
        else -> tokens.toString()
    }

    companion object {
        const val PREFS_NAME = "agentmeter_widget_prefs"
        const val KEY_ENDPOINT = "desktop_endpoint_url"
        const val KEY_TOKEN = "desktop_pairing_token"
    }
}
