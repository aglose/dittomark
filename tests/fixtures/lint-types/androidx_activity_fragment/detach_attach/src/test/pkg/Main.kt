package test.pkg

import android.annotation.SuppressLint
import androidx.fragment.app.Fragment
import androidx.fragment.app.FragmentManager

class SampleFragment : Fragment() {
    private val fieldFrag: Fragment = Fragment()

    fun getFrag(): Fragment = fieldFrag

    fun badChained(fm: FragmentManager, f: Fragment) {
        fm.beginTransaction()
            .detach(f)
            .attach(f)
            .commit()
    }

    fun badReverseOrder(fm: FragmentManager, f: Fragment) {
        fm.beginTransaction()
            .attach(f)
            .detach(f)
            .commit()
    }

    fun badNoCommit(fm: FragmentManager, f: Fragment) {
        fm.beginTransaction().detach(f).attach(f)
    }

    fun badLocalVar(fm: FragmentManager, f: Fragment) {
        val tx = fm.beginTransaction()
        tx.detach(f)
        tx.setReorderingAllowed(true)
        tx.attach(f)
        tx.commit()
    }

    fun badReassigned(fm: FragmentManager, f: Fragment) {
        var tx = fm.beginTransaction()
        tx = tx.detach(f)
        tx = tx.attach(f)
        tx.commit()
    }

    fun badApply(fm: FragmentManager, f: Fragment) {
        fm.beginTransaction().apply {
            detach(f)
            attach(f)
        }.commit()
    }

    fun badAlso(fm: FragmentManager, f: Fragment) {
        fm.beginTransaction().also {
            it.detach(f)
            it.attach(f)
        }.commit()
    }

    fun badWith(fm: FragmentManager, f: Fragment) {
        with(fm.beginTransaction()) {
            detach(f)
            attach(f)
            commit()
        }
    }

    fun badThis() {
        parentFragmentManager.beginTransaction()
            .detach(this)
            .attach(this)
            .commit()
    }

    fun badChildFm(f: Fragment) {
        childFragmentManager.beginTransaction()
            .detach(f)
            .attach(f)
            .commit()
    }

    fun badLetAndRun(fm: FragmentManager, f: Fragment) {
        fm.beginTransaction().let { tx ->
            tx.detach(f)
            tx.attach(f)
            tx.commit()
        }
        fm.beginTransaction().run {
            detach(f)
            attach(f)
            commit()
        }
    }

    fun badField(fm: FragmentManager) {
        fm.beginTransaction()
            .detach(fieldFrag)
            .attach(fieldFrag)
            .commit()
    }

    fun badMethodCallArg(fm: FragmentManager) {
        fm.beginTransaction()
            .detach(getFrag())
            .attach(getFrag())
            .commit()
    }

    fun badCtorArg(fm: FragmentManager) {
        fm.beginTransaction()
            .detach(SampleFragment())
            .attach(SampleFragment())
            .commit()
    }

    fun badSubclass(fm: FragmentManager, sub: SampleFragment) {
        fm.beginTransaction()
            .detach(sub)
            .attach(sub)
            .commit()
    }

    @Suppress("DetachAndAttachSameFragment")
    fun suppressedKotlin(fm: FragmentManager, f: Fragment) {
        fm.beginTransaction().detach(f).attach(f).commit()
    }

    @SuppressLint("DetachAndAttachSameFragment")
    fun suppressedLint(fm: FragmentManager, f: Fragment) {
        fm.beginTransaction().detach(f).attach(f).commit()
    }

    fun safeSeparateTransactions(fm: FragmentManager, f: Fragment) {
        fm.beginTransaction().detach(f).commit()
        fm.beginTransaction().attach(f).commit()
    }

    fun safeDifferentFragments(fm: FragmentManager, f1: Fragment, f2: Fragment) {
        fm.beginTransaction().detach(f1).attach(f2).commit()
    }

    fun safeOnlyDetach(fm: FragmentManager, f: Fragment) {
        fm.beginTransaction().detach(f).commit()
    }

    fun safeOnlyAttach(fm: FragmentManager, f: Fragment) {
        fm.beginTransaction().attach(f).commit()
    }

    fun safeOverwrittenLast(fm: FragmentManager, f1: Fragment, f2: Fragment) {
        fm.beginTransaction()
            .detach(f1)
            .attach(f1)
            .attach(f2)
            .commit()
    }

    @Suppress("DEPRECATION")
    fun safePlatformFragmentManager(
        fm: android.app.FragmentManager,
        f: android.app.Fragment,
    ) {
        fm.beginTransaction().detach(f).attach(f).commit()
    }
}
