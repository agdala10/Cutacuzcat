package org.agdala.cutacuscat

import android.os.Bundle
import android.widget.ArrayAdapter
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.ListView
import android.widget.TextView
import androidx.appcompat.app.AlertDialog
import androidx.appcompat.app.AppCompatActivity

class NotesActivity : AppCompatActivity() {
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
        title = "Notas"

        refresh()
        listView.setOnItemClickListener { _, _, position, _ ->
            if (position == 0) { newNote(); return@setOnItemClickListener }
            val note = state.notes.asReversed()[position - 1]
            showNote(note)
        }
        listView.setOnItemLongClickListener { _, _, position, _ ->
            if (position == 0) return@setOnItemLongClickListener true
            val note = state.notes.asReversed()[position - 1]
            AlertDialog.Builder(this)
                .setTitle(note.title.ifBlank { "Nota" })
                .setItems(arrayOf("Ver/Editar", "Eliminar")) { _, which ->
                    when (which) {
                        0 -> showNote(note)
                        1 -> { state.notes.remove(note); Store.save(this, state); refresh() }
                    }
                }.show()
            true
        }
    }

    private fun refresh() {
        val items = mutableListOf("+ Nueva nota")
        items.addAll(state.notes.asReversed().map { n ->
            val t = n.title.ifBlank { "(Sin título)" }
            val u = if (n.url.isBlank()) "" else "\n${n.url}"
            "$t$u\n${n.content.take(80)}"
        })
        listView.adapter = ArrayAdapter(this, android.R.layout.simple_list_item_1, items)
    }

    private fun newNote() { editNote(null) }

    private fun showNote(note: Note) { editNote(note) }

    private fun editNote(existing: Note?) {
        val titleInput = EditText(this).apply { hint = "Título"; setText(existing?.title ?: "") }
        val urlInput = EditText(this).apply { hint = "URL (opcional)"; setText(existing?.url ?: "") }
        val contentInput = EditText(this).apply {
            hint = "Nota / instrucciones"
            setText(existing?.content ?: "")
            minLines = 5
            gravity = android.view.Gravity.TOP
        }
        val container = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL; setPadding(48, 24, 48, 0)
            addView(TextView(this@NotesActivity).apply { text = "Título" })
            addView(titleInput)
            addView(TextView(this@NotesActivity).apply { text = "URL" })
            addView(urlInput)
            addView(TextView(this@NotesActivity).apply { text = "Contenido" })
            addView(contentInput)
        }
        AlertDialog.Builder(this)
            .setTitle(if (existing == null) "Nueva nota" else "Editar nota")
            .setView(container)
            .setPositiveButton("Guardar") { _, _ ->
                val note = existing ?: Note().also { state.notes.add(it) }
                note.title = titleInput.text.toString().trim()
                note.url = urlInput.text.toString().trim()
                note.content = contentInput.text.toString().trim()
                Store.save(this, state); refresh()
            }
            .setNegativeButton("Cancelar", null)
            .show()
    }
}
