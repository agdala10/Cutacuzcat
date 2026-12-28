package org.agdala.cutacuscat

import android.content.Context
import com.google.gson.Gson
import com.google.gson.GsonBuilder

object Store {
    private const val PREFS = "cutacuscat_prefs"
    private const val KEY_STATE = "state_json"
    private val gson: Gson = GsonBuilder().setPrettyPrinting().create()

    fun load(context: Context): AppState {
        val prefs = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
        val json = prefs.getString(KEY_STATE, null) ?: return AppState()
        return try {
            gson.fromJson(json, AppState::class.java) ?: AppState()
        } catch (_: Exception) {
            AppState()
        }
    }

    fun save(context: Context, state: AppState) {
        val prefs = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
        prefs.edit().putString(KEY_STATE, gson.toJson(state)).apply()
    }
}
