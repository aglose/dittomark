package test.pkg

import android.app.Fragment
import android.app.FragmentManager
import android.content.ContentResolver
import android.content.Context
import android.content.SharedPreferences
import android.database.sqlite.SQLiteDatabase
import android.graphics.SurfaceTexture
import android.net.Uri
import android.os.Parcel
import android.util.AttributeSet
import android.view.Surface
import java.io.FileDescriptor

class MySurface(st: SurfaceTexture) : Surface(st)

fun SharedPreferences.edit(commit: Boolean = false, action: SharedPreferences.Editor.() -> Unit) {
    val editor = edit()
    action(editor)
    if (commit) editor.commit() else editor.apply()
}

class EdgeCases(
    private val context: Context,
    private val resolver: ContentResolver,
    private val db: SQLiteDatabase,
    private val prefs: SharedPreferences,
    private val fm: FragmentManager,
    private val fragment: Fragment,
    private val uri: Uri,
    private val attrs: AttributeSet,
) {
    private fun getPrefs(): SharedPreferences = prefs

    fun prefEdgeCases(flag: Boolean) {
        // Chained receiver before edit()
        getPrefs().edit().putString("k", "v")

        // Commit inside apply {} lambda
        prefs.edit().apply {
            putString("k", "v")
            commit()
        }

        // Missing commit/apply inside also {}
        prefs.edit().also {
            it.putString("k", "v")
        }

        // Single-statement if without braces
        if (flag) prefs.edit().putInt("a", 1).commit()

        // Value used in if-expression
        val usedInIf = if (flag) prefs.edit().putInt("a", 1).commit() else false
        consumeBool(usedInIf)

        // Commit chained with .toString()
        prefs.edit().putInt("a", 1).commit().toString()

        // Extension edit {} with lambda arg (should not warn)
        prefs.edit {
            putString("k", "v")
        }
    }

    fun recycleEdgeCases(resIds: IntArray): FileDescriptor? {
        // Resources.Theme.obtainStyledAttributes (not Context/Resources)
        val themed = context.theme.obtainStyledAttributes(attrs, resIds, 0, 0)
        themed.getInt(0, 0)

        // Kotlin synthetic property on AssetFileDescriptor
        val afd1 = resolver.openAssetFileDescriptor(uri, "r")
        afd1?.parcelFileDescriptor?.close()

        // Callable reference to recycle
        val p = Parcel.obtain()
        val closeFn = p::recycle
        closeFn()

        // Try/finally close
        val c = db.rawQuery("SELECT 1", null)
        try {
            c.count
        } finally {
            c.close()
        }

        // Transaction via run {}
        fm.beginTransaction().run {
            add(0, fragment)
            commit()
        }

        // Callable reference to non-target method (should still warn)
        val p2 = Parcel.obtain()
        val strFn = p2::toString
        strFn()

        // Uncalled callable reference to recycle (should still warn)
        val p3 = Parcel.obtain()
        val unusedRecycle = p3::recycle
        consumeFn(unusedRecycle)

        // Nullable receiver calling Any?.toString() directly (without ?.)
        val cpc = resolver.acquireContentProviderClient(uri)
        cpc.toString()

        // Return detached fileDescriptor
        val pfd = resolver.openFileDescriptor(uri, "r")
        return pfd?.fileDescriptor
    }

    private fun consumeBool(b: Boolean) {}
    private fun consumeFn(f: () -> Unit) {}
}
