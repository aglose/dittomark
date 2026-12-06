@file:Suppress("DEPRECATION")

package test.pkg

import android.annotation.SuppressLint
import android.app.Activity
import android.app.Fragment
import android.app.FragmentManager
import android.content.Context
import android.view.View
import android.widget.Button
import android.widget.Checkable
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.TextView
import test.pkg.R.id.cb
import test.pkg.R.id.tv as aliasedTv

class MyEditText(c: Context) : EditText(c)

open class BaseFrag : Fragment()
class MyFrag : BaseFrag()
class OtherFrag : Fragment()

class ViewCastCases : Activity() {
    private var fieldView: ImageView? = null

    fun badExplicitCasts(rootView: View) {
        val a = findViewById(R.id.tv) as ImageView
        val b = findViewById(R.id.tv) as? ImageView
        val c = (findViewById(R.id.tv)) as ImageView
        val d = findViewById<ImageView>(R.id.tv) as ImageView
        val e = requireViewById(R.id.tv) as ImageView
        val f = rootView.findViewById(R.id.viewtag) as ImageView
        val g = findViewById(cb) as ImageView
        val h = findViewById(aliasedTv) as ImageView
        val i = findViewById(R.id.conflict) as ImageView
    }

    fun badImplicitCasts(rootView: View) {
        val a: ImageView = findViewById(R.id.tv)
        val b: ImageView? = findViewById<ImageView?>(R.id.tv)
        val c = findViewById<ImageView>(R.id.tv)
        val d: ImageView = requireViewById(R.id.btn)
        val e: LinearLayout = rootView.findViewById(R.id.conflict)
    }

    fun fragmentCasts(fm: FragmentManager) {
        val bad1 = fm.findFragmentByTag("my_frag") as OtherFrag
        val bad2: OtherFrag = fm.findFragmentByTag("frame_tag") as OtherFrag
        val ok1 = fm.findFragmentByTag("my_frag") as MyFrag
        val ok2 = fm.findFragmentByTag("my_frag") as BaseFrag
        val ok3 = fm.findFragmentByTag("my_frag") as Fragment
        val ok4 = fm.findFragmentByTag("unknown_tag") as OtherFrag
    }

    fun safeCases(rootView: View) {
        val same = findViewById(R.id.tv) as TextView
        val upcast1 = findViewById(R.id.btn) as TextView
        val upcast2 = findViewById(R.id.ib) as ImageView
        val checkable = findViewById(R.id.cb) as Checkable
        val baseView: View = findViewById(R.id.tv)
        val raw = findViewById(R.id.tv)
        val conflictOk = findViewById(R.id.conflict) as EditText
        val conflictOk2 = findViewById(R.id.conflict) as Button
        val customOk = findViewById(R.id.custom_et) as Button
        val frameworkId = findViewById(android.R.id.text1) as ImageView
        fieldView = findViewById(R.id.tv)
        val bang: ImageView = findViewById(R.id.tv)!!
        findViewById<ImageView>(R.id.tv).setImageAlpha(0)
        val frame: FrameLayout = rootView.findViewById(R.id.container)
    }

    fun returnNotChecked(): ImageView = findViewById(R.id.tv)

    fun blockReturnNotChecked(): ImageView {
        return findViewById(R.id.tv)
    }

    @SuppressLint("WrongViewCast")
    fun suppressedLint() {
        val a = findViewById(R.id.tv) as ImageView
    }

    @Suppress("WrongViewCast")
    fun suppressedKt() {
        val a: ImageView = findViewById(R.id.tv)
    }
}
