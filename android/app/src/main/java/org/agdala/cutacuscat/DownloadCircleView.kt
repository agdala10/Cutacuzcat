package org.agdala.cutacuscat

import android.content.Context
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.RectF
import android.util.AttributeSet
import android.view.View

class DownloadCircleView @JvmOverloads constructor(
    context: Context, attrs: AttributeSet? = null
) : View(context, attrs) {

    var progress: Int = 0
        set(value) { field = value.coerceIn(0, 100); invalidate() }
    var active: Boolean = false
        set(value) { field = value; visibility = if (value) VISIBLE else GONE; invalidate() }

    private val ringBg = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE; strokeWidth = 6f; color = Color.parseColor("#554CAF50")
    }
    private val ring = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE; strokeWidth = 6f; color = Color.parseColor("#90EE90"); strokeCap = Paint.Cap.ROUND
    }
    private val iconPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE; strokeWidth = 3f; color = Color.parseColor("#90EE90"); strokeCap = Paint.Cap.ROUND
    }
    private val textPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = Color.parseColor("#90EE90"); textSize = 18f; textAlign = Paint.Align.CENTER
    }
    private val arc = RectF()

    init { visibility = GONE }

    override fun onDraw(canvas: Canvas) {
        super.onDraw(canvas)
        val cx = width / 2f
        val cy = height / 2f
        val r = (minOf(width, height) / 2f) - 6f
        arc.set(cx - r, cy - r, cx + r, cy + r)
        canvas.drawArc(arc, -90f, 360f, false, ringBg)
        val sweep = 360f * (progress / 100f)
        if (sweep > 0f) canvas.drawArc(arc, -90f, sweep, false, ring)

        // download icon
        canvas.drawLine(cx, cy - 10f, cx, cy + 4f, iconPaint)
        canvas.drawLine(cx - 5f, cy - 1f, cx, cy + 5f, iconPaint)
        canvas.drawLine(cx + 5f, cy - 1f, cx, cy + 5f, iconPaint)
        canvas.drawLine(cx - 7f, cy + 9f, cx + 7f, cy + 9f, iconPaint)

        if (progress > 0) {
            canvas.drawText("$progress%", cx, cy + 24f, textPaint)
        }
    }
}
