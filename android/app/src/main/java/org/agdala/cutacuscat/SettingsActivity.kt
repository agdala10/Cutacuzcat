package org.agdala.cutacuscat

import android.os.Bundle
import android.webkit.CookieManager
import android.widget.*
import androidx.appcompat.app.AlertDialog
import androidx.appcompat.app.AppCompatActivity

class SettingsActivity : AppCompatActivity() {
    private lateinit var state: AppState
    private lateinit var homeInput: EditText
    private lateinit var spinner: Spinner
    private lateinit var themeSpinner: Spinner
    private lateinit var jsCheck: CheckBox
    private lateinit var adCheck: CheckBox
    private lateinit var autofillCheck: CheckBox
    private lateinit var passCheck: CheckBox
    private lateinit var profileSpinner: Spinner
    private var engines: List<SearchEngine> = emptyList()

    private fun saveNow(showToast: Boolean = false) {
        state.homePage = homeInput.text.toString().trim().ifEmpty { "https://www.rust-lang.org/" }
        if (::spinner.isInitialized && engines.isNotEmpty()) state.searchEngine = engines[spinner.selectedItemPosition]
        if (::themeSpinner.isInitialized) {
            state.theme = when (themeSpinner.selectedItemPosition) {
                1 -> ThemeMode.LIGHT
                2 -> ThemeMode.DARK
                else -> ThemeMode.SYSTEM
            }
        }
        state.javascriptEnabled = jsCheck.isChecked
        state.adBlocker = adCheck.isChecked
        state.formAutofill = autofillCheck.isChecked
        state.passwordManager = passCheck.isChecked
        if (::profileSpinner.isInitialized && state.profiles.isNotEmpty()) {
            state.activeProfile = profileSpinner.selectedItemPosition.coerceIn(0, (state.profiles.size - 1).coerceAtLeast(0))
        }
        Store.save(this, state)
        if (showToast) Toast.makeText(this, "Configuración guardada", Toast.LENGTH_SHORT).show()
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        Store.applyTheme(Store.load(this).theme)
        state = Store.load(this)
        title = "Configuración"

        val root = ScrollView(this)
        val layout = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(32, 24, 32, 32)
            setBackgroundColor(resources.getColor(R.color.cc_bg, theme))
        }
        root.addView(layout)
        root.setBackgroundColor(resources.getColor(R.color.cc_bg, theme))
        root.fitsSystemWindows = true
        root.clipToPadding = false
        setContentView(root)

        fun label(text: String) = TextView(this).apply {
            this.text = text
            setTextColor(resources.getColor(R.color.cc_text, theme))
            textSize = 15f
            setPadding(0, 20, 0, 8)
        }

        layout.addView(label("Página de inicio"))
        homeInput = EditText(this).apply {
            setText(state.homePage)
            setTextColor(resources.getColor(R.color.cc_text, theme))
            setHintTextColor(resources.getColor(R.color.cc_text_dim, theme))
        }
        layout.addView(homeInput)

        layout.addView(label("Buscador"))
        engines = SearchEngine.values().toList()
        spinner = Spinner(this)
        spinner.adapter = ArrayAdapter(this, android.R.layout.simple_spinner_dropdown_item, engines.map { it.label })
        spinner.setSelection(engines.indexOf(state.searchEngine).coerceAtLeast(0))
        layout.addView(spinner)

        layout.addView(label("Tema"))
        themeSpinner = Spinner(this)
        val themeOptions = listOf("Automático (sistema)", "Claro", "Oscuro")
        themeSpinner.adapter = ArrayAdapter(this, android.R.layout.simple_spinner_dropdown_item, themeOptions)
        themeSpinner.setSelection(when (state.theme) { ThemeMode.LIGHT -> 1; ThemeMode.DARK -> 2; else -> 0 })
        layout.addView(themeSpinner)

        jsCheck = CheckBox(this).apply {
            text = "Habilitar JavaScript"
            isChecked = state.javascriptEnabled
            setTextColor(resources.getColor(R.color.cc_text, theme))
        }
        layout.addView(jsCheck)

        adCheck = CheckBox(this).apply {
            text = "Bloqueador de anuncios/rastreadores"
            isChecked = state.adBlocker
            setTextColor(resources.getColor(R.color.cc_text, theme))
        }
        layout.addView(adCheck)

        autofillCheck = CheckBox(this).apply {
            text = "Autocompletado de formularios"
            isChecked = state.formAutofill
            setTextColor(resources.getColor(R.color.cc_text, theme))
        }
        layout.addView(autofillCheck)

        passCheck = CheckBox(this).apply {
            text = "Administrador de contraseñas (local)"
            isChecked = state.passwordManager
            setTextColor(resources.getColor(R.color.cc_text, theme))
        }
        layout.addView(passCheck)

        layout.addView(label("Perfil activo"))
        profileSpinner = Spinner(this)
        fun refreshProfiles() {
            profileSpinner.adapter = ArrayAdapter(this, android.R.layout.simple_spinner_dropdown_item, state.profiles.map { it.name })
            profileSpinner.setSelection(state.activeProfile.coerceIn(0, (state.profiles.size - 1).coerceAtLeast(0)))
        }
        refreshProfiles()
        layout.addView(profileSpinner)

        val addProfileBtn = Button(this).apply { text = "Nuevo perfil" }
        addProfileBtn.setOnClickListener {
            val input = EditText(this)
            input.hint = "Nombre del perfil"
            AlertDialog.Builder(this).setTitle("Nuevo perfil").setView(input)
                .setPositiveButton("Crear") { _, _ ->
                    val name = input.text.toString().trim()
                    if (name.isNotEmpty()) {
                        state.profiles.add(Profile(name = name))
                        state.activeProfile = state.profiles.lastIndex
                        Store.save(this, state)
                        refreshProfiles()
                    }
                }.setNegativeButton("Cancelar", null).show()
        }
        layout.addView(addProfileBtn)


        // auto-save on toggle changes
        jsCheck.setOnCheckedChangeListener { _, _ -> saveNow() }
        adCheck.setOnCheckedChangeListener { _, _ -> saveNow() }
        autofillCheck.setOnCheckedChangeListener { _, _ -> saveNow() }
        passCheck.setOnCheckedChangeListener { _, _ -> saveNow() }
        themeSpinner.onItemSelectedListener = object : android.widget.AdapterView.OnItemSelectedListener {
            override fun onItemSelected(parent: android.widget.AdapterView<*>?, view: android.view.View?, position: Int, id: Long) {
                val mode = when (position) { 1 -> ThemeMode.LIGHT; 2 -> ThemeMode.DARK; else -> ThemeMode.SYSTEM }
                if (mode != state.theme) { state.theme = mode; Store.save(this@SettingsActivity, state); Store.applyTheme(mode) }
            }
            override fun onNothingSelected(parent: android.widget.AdapterView<*>?) {}
        }

        val saveBtn = Button(this).apply { text = "Guardar configuración" }
        saveBtn.setOnClickListener {
            saveNow(showToast = true)
            finish()
        }
        layout.addView(saveBtn)

        val clearHistoryBtn = Button(this).apply { text = "Borrar historial" }
        clearHistoryBtn.setOnClickListener {
            state.history.clear(); Store.save(this, state)
            Toast.makeText(this, "Historial borrado", Toast.LENGTH_SHORT).show()
        }
        layout.addView(clearHistoryBtn)

        val clearCookiesBtn = Button(this).apply { text = "Borrar cookies" }
        clearCookiesBtn.setOnClickListener {
            CookieManager.getInstance().removeAllCookies(null)
            CookieManager.getInstance().flush()
            Toast.makeText(this, "Cookies borradas", Toast.LENGTH_SHORT).show()
        }
        layout.addView(clearCookiesBtn)

        val clearAllBtn = Button(this).apply { text = "Borrar todo (historial, cookies, notas)" }
        clearAllBtn.setOnClickListener {
            AlertDialog.Builder(this).setTitle("Borrar todo")
                .setMessage("Esto borrará historial, cookies y notas. ¿Continuar?")
                .setPositiveButton("Borrar") { _, _ ->
                    state.history.clear(); state.notes.clear(); Store.save(this, state)
                    CookieManager.getInstance().removeAllCookies(null)
                    CookieManager.getInstance().flush()
                    Toast.makeText(this, "Datos borrados", Toast.LENGTH_SHORT).show()
                }.setNegativeButton("Cancelar", null).show()
        }
        layout.addView(clearAllBtn)
    }

    override fun onPause() {
        super.onPause()
        saveNow(showToast = false)
    }
}
