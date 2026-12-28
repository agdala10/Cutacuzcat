package org.agdala.cutacuscat

import android.os.Bundle
import android.widget.ArrayAdapter
import android.widget.ListView
import androidx.appcompat.app.AlertDialog
import androidx.appcompat.app.AppCompatActivity
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

class HistoryActivity : AppCompatActivity() {
    private lateinit var state: AppState
    private lateinit var listView: ListView

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        Store.applyTheme(Store.load(this).theme)
        state = Store.load(this)
        listView = ListView(this)
        listView.setBackgroundColor(resources.getColor(R.color.cc_bg, theme))
        listView.fitsSystemWindows = true
        listView.clipToPadding = false
        setContentView(listView)
        title = "Historial"

        refresh()

        listView.setOnItemClickListener { _, _, position, _ ->
            val items = filtered()
            val entry = items[position]
            NavBus.pendingUrl = entry.url
            finish()
        }
        listView.setOnItemLongClickListener { _, _, position, _ ->
            val entry = filtered()[position]
            AlertDialog.Builder(this)
                .setTitle(entry.title.ifBlank { entry.url })
                .setItems(arrayOf("Abrir", "Eliminar", "Borrar todo el historial")) { _, which ->
                    when (which) {
                        0 -> { NavBus.pendingUrl = entry.url; finish() }
                        1 -> { state.history.remove(entry); Store.save(this, state); refresh() }
                        2 -> { state.history.clear(); Store.save(this, state); refresh() }
                    }
                }.show()
            true
        }
    }

    private fun filtered(): List<HistoryEntry> = state.history.asReversed()

    private fun refresh() {
        val fmt = SimpleDateFormat("dd/MM/yyyy HH:mm", Locale.getDefault())
        val items = filtered().map { e ->
            val t = try { fmt.format(Date(e.time)) } catch (_: Exception) { "" }
            "${e.title.ifBlank { e.url }}\n${e.url}\n$t · ${e.profile}"
        }
        listView.adapter = ArrayAdapter(this, android.R.layout.simple_list_item_1, items)
    }
}
