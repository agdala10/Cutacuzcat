package org.agdala.cutacuscat

import android.content.Context
import androidx.appcompat.app.AppCompatDelegate
import com.google.gson.Gson
import com.google.gson.GsonBuilder

object Store {
    private const val PREFS = "cutacuscat_prefs"
    private const val KEY_STATE = "state_json"
    private val gson: Gson = GsonBuilder().setPrettyPrinting().create()

    fun applyTheme(mode: ThemeMode) {
        val night = when (mode) {
            ThemeMode.DARK -> AppCompatDelegate.MODE_NIGHT_YES
            ThemeMode.LIGHT -> AppCompatDelegate.MODE_NIGHT_NO
            ThemeMode.SYSTEM -> AppCompatDelegate.MODE_NIGHT_FOLLOW_SYSTEM
        }
        AppCompatDelegate.setDefaultNightMode(night)
    }

    fun load(context: Context): AppState {
        val prefs = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
        val json = prefs.getString(KEY_STATE, null) ?: return AppState()
        return try {
            val state = gson.fromJson(json, AppState::class.java) ?: AppState()
            // migrate old default home page
            if (state.homePage.isBlank() || state.homePage == "https://www.rust-lang.org/") {
                state.homePage = "https://agdala10.github.io/Cutacuzcat/"
            }
            state
        } catch (_: Exception) {
            AppState()
        }
    }

    fun save(context: Context, state: AppState) {
        val prefs = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
        prefs.edit().putString(KEY_STATE, gson.toJson(state)).apply()
    }
}
