package test.pkg

import android.annotation.SuppressLint
import android.app.DialogFragment
import android.app.Fragment
import android.app.FragmentManager
import android.app.FragmentTransaction
import android.content.SharedPreferences

class PrefsAndTxCases(
    private val prefs: SharedPreferences,
    private val fm: FragmentManager,
    private val fragment: Fragment,
    private val dialog: DialogFragment,
) {
    private var savedEditor: SharedPreferences.Editor? = null
    private var savedTx: FragmentTransaction? = null

    // --- SharedPreferences: CommitPrefEdits ---

    fun badPrefNoCommit() {
        val editor = prefs.edit()
        editor.putString("k", "v")
    }

    fun badPrefChainedNoCommit() {
        prefs.edit().putBoolean("flag", true).putInt("n", 1)
    }

    fun badPrefScopeNoCommit() {
        prefs.edit().apply {
            putString("a", "b")
        }
    }

    // --- SharedPreferences: ApplySharedPref ---

    fun badPrefCommitUnused() {
        prefs.edit().putString("k", "v").commit()
    }

    fun badPrefCommitVariableUnused() {
        val editor = prefs.edit()
        editor.putInt("x", 1)
        editor.commit()
    }

    fun badPrefCommitInIfBranch(flag: Boolean) {
        if (flag) {
            prefs.edit().putInt("x", 1).commit()
        }
    }

    // --- SharedPreferences: Negative cases ---

    fun goodPrefApply() {
        prefs.edit().putString("k", "v").apply()

        val editor = prefs.edit()
        editor.putInt("x", 2)
        editor.apply()

        prefs.edit().apply {
            putString("a", "b")
            apply()
        }
    }

    fun goodPrefCommitValueUsed(flag: Boolean): Boolean {
        val ok = prefs.edit().putString("k", "v").commit()
        if (prefs.edit().putInt("a", 1).commit()) {
            consumeBool(ok)
        }
        val neg = !prefs.edit().putInt("b", 2).commit()
        consumeBool(neg)
        consumeBool(prefs.edit().putInt("c", 3).commit())
        val combined = flag && prefs.edit().putInt("d", 4).commit()
        consumeBool(combined)
        while (prefs.edit().putInt("e", 5).commit()) {
            break
        }
        return prefs.edit().putInt("f", 6).commit()
    }

    fun goodPrefCommitExpressionBody(): Boolean = prefs.edit().putString("k", "v").commit()

    fun goodPrefEscaped(): SharedPreferences.Editor {
        savedEditor = prefs.edit()
        consumeEditor(prefs.edit())
        return prefs.edit()
    }

    @SuppressLint("CommitPrefEdits", "ApplySharedPref")
    fun suppressedPrefs() {
        prefs.edit().putString("k", "v")
        prefs.edit().putString("k", "v").commit()
    }

    // --- FragmentTransaction: CommitTransaction ---

    fun badTxNoCommit() {
        val tx = fm.beginTransaction()
        tx.add(0, fragment)
    }

    fun badTxChainedNoCommit() {
        fm.beginTransaction().add(0, fragment).addToBackStack(null)
    }

    // --- FragmentTransaction: Negative cases ---

    fun goodTxCommits() {
        fm.beginTransaction().add(0, fragment).commit()
        fm.beginTransaction().add(0, fragment).commitAllowingStateLoss()
        fm.beginTransaction().add(0, fragment).commitNow()
        fm.beginTransaction().add(0, fragment).commitNowAllowingStateLoss()

        val tx = fm.beginTransaction()
        dialog.show(tx, "dlg")
    }

    fun goodTxEscaped(): FragmentTransaction {
        savedTx = fm.beginTransaction()
        consumeTx(fm.beginTransaction())
        return fm.beginTransaction()
    }

    @SuppressLint("CommitTransaction")
    fun suppressedTx() {
        fm.beginTransaction().add(0, fragment)
    }

    private fun consumeBool(b: Boolean) {}
    private fun consumeEditor(e: SharedPreferences.Editor) {}
    private fun consumeTx(t: FragmentTransaction) {}
}
