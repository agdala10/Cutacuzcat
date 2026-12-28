package org.agdala.cutacuscat

import android.os.Bundle
import android.widget.ArrayAdapter
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.ListView
import android.widget.Toast
import androidx.appcompat.app.AlertDialog
import androidx.appcompat.app.AppCompatActivity

class BookmarksActivity : AppCompatActivity() {
    private lateinit var state: AppState
    private lateinit var listView: ListView
    private lateinit var adapter: ArrayAdapter<String>

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        Store.applyTheme(Store.load(this).theme)
        state = Store.load(this)
        listView = ListView(this)
        listView.setBackgroundColor(resources.getColor(R.color.cc_bg, theme))
        listView.fitsSystemWindows = true
        listView.clipToPadding = false
        setContentView(listView)
        title = "Marcadores - ${currentProfile().name}"

        refresh()
        listView.setOnItemClickListener { _, _, position, _ ->
            val b = currentProfile().bookmarks[position]
            NavBus.pendingUrl = b.url
            finish()
        }
        listView.setOnItemLongClickListener { _, _, position, _ ->
            val b = currentProfile().bookmarks[position]
            AlertDialog.Builder(this)
                .setTitle(b.name)
                .setItems(arrayOf("Abrir", "Editar", "Eliminar")) { _, which ->
                    when (which) {
                        0 -> { NavBus.pendingUrl = b.url; finish() }
                        1 -> editBookmark(position)
                        2 -> {
                            currentProfile().bookmarks.removeAt(position)
                            Store.save(this, state); refresh()
                        }
                    }
                }.show()
            true
        }
    }

    private fun currentProfile(): Profile {
        if (state.profiles.isEmpty()) state.profiles.add(Profile("Personal"))
        if (state.activeProfile !in state.profiles.indices) state.activeProfile = 0
        return state.profiles[state.activeProfile]
    }

    private fun refresh() {
        val items = currentProfile().bookmarks.map { "${it.name}\n${it.url}" }
        adapter = ArrayAdapter(this, android.R.layout.simple_list_item_1, items)
        listView.adapter = adapter
    }

    private fun editBookmark(index: Int) {
        val b = currentProfile().bookmarks[index]
        val nameInput = EditText(this).apply { setText(b.name) }
        val urlInput = EditText(this).apply { setText(b.url) }
        val container = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL; setPadding(48, 24, 48, 0)
            addView(nameInput); addView(urlInput)
        }
        AlertDialog.Builder(this).setTitle("Editar marcador").setView(container)
            .setPositiveButton("Guardar") { _, _ ->
                b.name = nameInput.text.toString().trim().ifEmpty { b.name }
                b.url = urlInput.text.toString().trim().ifEmpty { b.url }
                Store.save(this, state); refresh()
            }.setNegativeButton("Cancelar", null).show()
    }
}
