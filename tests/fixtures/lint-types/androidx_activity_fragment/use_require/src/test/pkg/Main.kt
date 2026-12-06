package test.pkg

import android.annotation.SuppressLint
import android.content.Context
import androidx.fragment.app.DialogFragment
import androidx.fragment.app.Fragment
import java.util.Objects

open class BaseFrag : Fragment()

class SubFrag : BaseFrag() {
    fun badBangBang() {
        // All 7 method calls with !!
        val a1 = getArguments()!!
        val a2 = getContext()!!
        val a3 = getActivity()!!
        @Suppress("DEPRECATION")
        val a4 = getFragmentManager()!!
        val a5 = getHost()!!
        val a6 = getParentFragment()!!
        val a7 = getView()!!

        // All 7 property references with !!
        val p1 = arguments!!
        val p2 = context!!
        val p3 = activity!!
        @Suppress("DEPRECATION")
        val p4 = fragmentManager!!
        val p5 = host!!
        val p6 = parentFragment!!
        val p7 = view!!

        // Qualified with this
        val t1 = this.context!!
        val t2 = this.getContext()!!

        // Parenthesized
        val par1 = (context)!!
        val par2 = (getContext())!!

        // Member access after !!
        val res = context!!.resources
        val res2 = getContext()!!.resources

        // Chained safe call with trailing !!
        val safe1 = context?.resources!!
        val safe2 = getContext()?.resources!!
        val safe3 = parentFragment?.view!!

        // checkNotNull / Objects.requireNonNull (1-arg)
        val c1 = checkNotNull(context)
        val c2 = checkNotNull(getContext())
        val c3 = checkNotNull(arguments)
        val c4 = checkNotNull((activity))
        val c5 = checkNotNull(context?.resources)
        val r1 = Objects.requireNonNull(context)
        val r2 = Objects.requireNonNull(getView())

        // Suppressed
        @Suppress("UseRequireInsteadOfGet")
        val s1 = context!!
    }

    @SuppressLint("UseRequireInsteadOfGet")
    fun suppressedFun() {
        val x = context!!
        val y = checkNotNull(getActivity())
    }

    fun safeUsages(context: Context?) {
        // Parameter shadowing local `context`
        val p = context!!
        val pc = checkNotNull(context)
        // Local variable shadowing `view`
        val view: android.view.View? = null
        val v = view!!
        val vc = checkNotNull(view)
        // Proper require* APIs
        val ok1 = requireContext()
        val ok2 = requireActivity()
        val ok3 = requireView()
        // Safe call without !!
        val ok4 = getContext()?.resources
        val ok5 = activity?.packageName
        // requireNotNull is NOT flagged by lint's KNOWN_NULLCHECKS
        val ok6 = requireNotNull(getContext())
        val ok7 = requireNotNull(arguments)
        // 2-arg checkNotNull / requireNonNull with custom message
        val ok8 = checkNotNull(getContext()) { "custom" }
        val ok9 = checkNotNull(arguments) { "custom" }
        val ok10 = Objects.requireNonNull(getContext(), "custom")
        // Non-requirable getters
        val ok11 = tag!!
        val ok12 = getTag()!!
    }
}

class MyDialog : DialogFragment() {
    fun testDialog() {
        val c = context!!
        val g = getActivity()!!
    }
}

class ExternalHolder(private val frag: Fragment, private val sub: SubFrag) {
    fun testQualified() {
        val a = frag.context!!
        val b = frag.getContext()!!
        val c = sub.activity!!
        val d = sub.getView()!!
        val e = (frag.context)!!
        val f = checkNotNull(frag.context)
        val g = checkNotNull(frag.getArguments())
        val h = Objects.requireNonNull(sub.host)
        val i = frag.context?.resources!!
    }
}

class NotAFragment {
    private val context: Context? = null
    fun getContext(): Context? = context
    fun testNonFragment() {
        val a = context!!
        val b = getContext()!!
        val c = checkNotNull(context)
        val d = Objects.requireNonNull(getContext())
    }
}
