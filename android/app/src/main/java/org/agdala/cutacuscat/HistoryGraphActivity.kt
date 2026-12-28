package org.agdala.cutacuscat

import android.content.Context
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.os.Bundle
import android.view.Gravity
import android.view.View
import android.widget.*
import androidx.appcompat.app.AlertDialog
import androidx.appcompat.app.AppCompatActivity
import java.text.SimpleDateFormat
import java.util.*
import kotlin.math.*

class HistoryGraphActivity : AppCompatActivity() {
    private lateinit var state: AppState
    private var mode = 0 // 0=day,1=week,2=month
    private lateinit var graphView: GraphView
    private lateinit var listView: ListView
    private lateinit var infoText: TextView
    private var domainStats: List<DomainStat> = emptyList()

    data class DomainStat(val domain: String, val count: Int, val urls: List<HistoryEntry>)

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        Store.applyTheme(Store.load(this).theme)
        state = Store.load(this)
        title = "Cookies e historial (gráfico)"

        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setBackgroundColor(resources.getColor(R.color.cc_bg, theme))
            fitsSystemWindows = true
        }

        val controls = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER
            setPadding(16, 12, 16, 8)
        }
        val dayBtn = Button(this).apply { text = "Día" }
        val weekBtn = Button(this).apply { text = "Semana" }
        val monthBtn = Button(this).apply { text = "Mes" }
        controls.addView(dayBtn)
        controls.addView(weekBtn)
        controls.addView(monthBtn)

        infoText = TextView(this).apply {
            setTextColor(resources.getColor(R.color.cc_text_dim, theme))
            setPadding(24, 4, 24, 8)
            text = ""
        }

        graphView = GraphView(this)
        graphView.layoutParams = LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, 700)
        graphView.setBackgroundColor(resources.getColor(R.color.cc_bg_alt, theme))

        listView = ListView(this).apply {
            setBackgroundColor(resources.getColor(R.color.cc_bg, theme))
        }

        root.addView(controls)
        root.addView(infoText)
        root.addView(graphView)
        root.addView(TextView(this).apply {
            text = "Sitios (toca para ver páginas)"
            setTextColor(resources.getColor(R.color.cc_text, theme))
            setPadding(24, 12, 24, 8)
            textSize = 14f
        })
        root.addView(listView, LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, 0, 1f))
        setContentView(root)

        fun setMode(m: Int) { mode = m; refresh() }
        dayBtn.setOnClickListener { setMode(0) }
        weekBtn.setOnClickListener { setMode(1) }
        monthBtn.setOnClickListener { setMode(2) }

        graphView.onNodeClick = { stat -> showDomain(stat) }
        listView.setOnItemClickListener { _, _, pos, _ -> showDomain(domainStats[pos]) }

        refresh()
    }

    private fun refresh() {
        val now = System.currentTimeMillis()
        val since = when (mode) {
            0 -> now - 24L * 60 * 60 * 1000
            1 -> now - 7L * 24 * 60 * 60 * 1000
            else -> now - 30L * 24 * 60 * 60 * 1000
        }
        val profile = state.profiles.getOrNull(state.activeProfile)?.name ?: "Personal"
        val items = state.history.filter { it.time >= since && (it.profile == profile || it.profile.isBlank()) }
        val grouped = items.groupBy { UrlUtils.hostOf(it.url).ifBlank { it.url } }
        domainStats = grouped.map { (domain, entries) ->
            DomainStat(domain, entries.size, entries.sortedByDescending { it.time })
        }.sortedByDescending { it.count }.take(20)

        val label = when (mode) { 0 -> "hoy"; 1 -> "última semana"; else -> "último mes" }
        infoText.text = "Perfil: $profile · ${domainStats.size} sitios · ${items.size} visitas ($label)"
        graphView.setData(domainStats)
        val fmt = SimpleDateFormat("dd/MM HH:mm", Locale.getDefault())
        listView.adapter = ArrayAdapter(this, android.R.layout.simple_list_item_1, domainStats.map {
            "${it.domain}  (${it.count} visitas)\nÚltima: ${fmt.format(Date(it.urls.first().time))}"
        })
    }

    private fun showDomain(stat: DomainStat) {
        val fmt = SimpleDateFormat("dd/MM HH:mm", Locale.getDefault())
        val items = stat.urls.take(50).map { "${it.title.ifBlank { it.url }}\n${it.url}\n${fmt.format(Date(it.time))}" }
        AlertDialog.Builder(this)
            .setTitle(stat.domain)
            .setItems(items.toTypedArray()) { _, which ->
                NavBus.pendingUrl = stat.urls[which].url
                finish()
            }
            .setNegativeButton("Cerrar", null)
            .show()
    }
}

class GraphView(context: Context) : View(context) {
    private var data: List<HistoryGraphActivity.DomainStat> = emptyList()
    private val nodePaint = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = Color.parseColor("#4DA3FF") }
    private val edgePaint = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = Color.parseColor("#446688"); strokeWidth = 2f }
    private val textPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = Color.parseColor("#EAF2FF"); textSize = 26f }
    private val smallPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = Color.parseColor("#A9BDD8"); textSize = 20f }
    private val centerPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = Color.parseColor("#E05A6A") }
    private data class Node(val stat: HistoryGraphActivity.DomainStat, val x: Float, val y: Float, val r: Float)
    private var nodes: List<Node> = emptyList()
    var onNodeClick: ((HistoryGraphActivity.DomainStat) -> Unit)? = null

    fun setData(items: List<HistoryGraphActivity.DomainStat>) {
        data = items
        requestLayout()
        invalidate()
    }

    override fun onSizeChanged(w: Int, h: Int, oldw: Int, oldh: Int) { super.onSizeChanged(w,h,oldw,oldh); compute() }
    override fun onDraw(canvas: Canvas) {
        super.onDraw(canvas)
        if (nodes.isEmpty()) compute()
        val cx = width / 2f
        val cy = height / 2f
        // edges
        for (n in nodes) canvas.drawLine(cx, cy, n.x, n.y, edgePaint)
        // center
        canvas.drawCircle(cx, cy, 28f, centerPaint)
        canvas.drawText("Tú", cx - 14f, cy + 7f, textPaint)
        // nodes
        for (n in nodes) {
            nodePaint.alpha = 220
            canvas.drawCircle(n.x, n.y, n.r, nodePaint)
            val label = n.stat.domain.take(14)
            canvas.drawText(label, n.x - n.r, n.y + n.r + 24f, smallPaint)
        }
    }

    private fun compute() {
        if (width == 0 || height == 0) return
        val cx = width / 2f
        val cy = height / 2f
        val maxR = min(width, height) * 0.35f
        val maxCount = (data.maxOfOrNull { it.count } ?: 1).coerceAtLeast(1)
        nodes = data.mapIndexed { i, s ->
            val angle = (2 * Math.PI * i / max(1, data.size)) - Math.PI / 2
            val radius = 18f + (s.count.toFloat() / maxCount) * 26f
            val dist = maxR * (0.55f + 0.35f * ((i % 3) / 2f))
            Node(s, cx + (cos(angle) * dist).toFloat(), cy + (sin(angle) * dist).toFloat(), radius)
        }
    }

    override fun onTouchEvent(event: android.view.MotionEvent): Boolean {
        if (event.action == android.view.MotionEvent.ACTION_UP) {
            val x = event.x; val y = event.y
            val hit = nodes.firstOrNull { hypot((x - it.x).toDouble(), (y - it.y).toDouble()) <= it.r + 12 }
            if (hit != null) { onNodeClick?.invoke(hit.stat); return true }
        }
        return true
    }
}
