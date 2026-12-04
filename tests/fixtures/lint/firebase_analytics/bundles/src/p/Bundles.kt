package p

import android.os.Bundle
import com.google.firebase.analytics.FirebaseAnalytics

class Bundles(private val fa: FirebaseAnalytics) {
    private val field = Bundle()

    fun a(b: Bundle) {
        val bundle = Bundle()
        bundle.putString("bad name", "v")
        bundle.putLong("1bad", 1L)
        bundle.putDouble("firebase_p", 1.0)
        bundle.putString("good", "v")
        bundle.putInt("bad name2", 1)
        bundle.putString("this_is_a_very_long_param_name_over_forty_c", "v")
        (bundle).putString("", "v")
        fa.logEvent("ok_event", bundle)
        fa.logEvent("ok_event", (bundle))
        fa.logEvent("bad event", bundle)
        fa.logEvent("ok_event", Bundle().apply { putString("bad name", "v") })
        val other = Bundle()
        other.putString("ok", "v")
        fa.logEvent("ok_event", other)
        fa.logEvent("ok_event", makeBundle())
        val made = makeBundle()
        fa.logEvent("ok_event", made)
        val made2 = this.exprBundle()
        fa.logEvent("ok_event", made2)
        field.putString("field bad", "x")
        fa.logEvent("ok_event", field)
        this.field.putString("this field bad", "x")
        fa.logEvent("ok_event", this.field)
        b.putString("param bad", "x")
        fa.logEvent("ok_event", b)
    }
    fun makeBundle(): Bundle {
        val r = Bundle()
        r.putString("made bad", "x")
        return r
    }
    fun exprBundle() = field
    val prop = fa.logEvent("ok_event", field)
}
