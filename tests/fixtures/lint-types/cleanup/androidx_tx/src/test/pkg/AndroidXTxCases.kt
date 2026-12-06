package test.pkg

import androidx.fragment.app.DialogFragment
import androidx.fragment.app.Fragment
import androidx.fragment.app.FragmentManager

class AndroidXTxCases(
    private val fm: FragmentManager,
    private val fragment: Fragment,
    private val dialog: DialogFragment,
) {
    fun badAndroidXTx() {
        val tx = fm.beginTransaction()
        tx.add(0, fragment)
    }

    fun goodAndroidXTx() {
        fm.beginTransaction().add(0, fragment).commit()
        fm.beginTransaction().add(0, fragment).commitAllowingStateLoss()
        fm.beginTransaction().add(0, fragment).commitNow()
        fm.beginTransaction().add(0, fragment).commitNowAllowingStateLoss()

        val tx = fm.beginTransaction()
        dialog.show(tx, "tag")
    }
}
