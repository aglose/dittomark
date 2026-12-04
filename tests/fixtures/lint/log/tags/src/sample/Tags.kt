package sample

import android.util.Log

private const val TAG = "MyVeryLongTagNameThatIsTooLong"
private val TAG2 = "AnotherVeryLongTagNameHere12"
private var TAG3 = "AnotherVeryLongTagNameHere13"
private val TAG4 get() = "AnotherVeryLongTagNameHere14"
val TAG5 = TAG + "_suffix"
val TAG6 by lazy { "LazyTagThatIsWayTooLongXXXXX" }

class Foo {
    companion object {
        const val CTAG = "CompanionTagThatIsWayTooLong"
        private val LT = "CompanionValTagThatIsWayTooLong"
    }
    private val member = "MemberTagValueThatIsTooLong123"
    var varTag = "VarTagValueThatIsTooLongXXXXXX"

    fun f(p: String, n: Int) {
        Log.d("ShortTag", "msg")
        Log.d("ThisTagIsDefinitelyLongerThan23", "msg")
        Log.d(TAG, "m")
        Log.d(TAG2, "m")
        Log.d(TAG3, "m")
        Log.d(TAG4, "m")
        Log.d(TAG5, "m")
        Log.d(TAG6, "m")
        Log.d(CTAG, "m")
        Log.d(LT, "m")
        Log.d(member, "m")
        Log.d(varTag, "m")
        Log.d(Foo.CTAG, "m")
        Log.d(this.member, "m")
        Log.d("Prefix" + p, "m")
        Log.d("PrefixPrefixPrefixPrefix_" + p, "m")
        Log.d("PrefixPrefixPrefixPrefix_$p", "m")
        Log.d("${p}PrefixPrefixPrefixPrefix_", "m")
        Log.d("Tagéééééééééééééééééééééééé", "m")
        Log.d("Tag\tTabTabTabTabTabTabTabTab", "m")
        Log.d("Tag😀😀😀😀😀😀😀😀😀😀", "m")
        Log.d("Tag😀😀😀😀😀😀😀😀😀😀😀", "m")
        Log.println(Log.INFO, "PrintlnTagThatIsWayTooLong", "m")
        Log.isLoggable("IsLoggableTagThatIsWayTooLong", Log.DEBUG)
        Log.w("WarnTagThatIsWayTooLongXX", Throwable())
        Log.w("WarnTagThatIsWayTooLongX2", "m", Throwable())
        Log.e("ErrorTagThatIsWayTooLongXX", "m", Throwable())
        Log.i("InfoTagThatIsWayTooLongXXX", "m")
        Log.v("VerboseTagThatIsWayTooLong", "m")
        Log.wtf("WtfTagThatIsWayTooLongXXXXXX", "m")
        Log.d("OneArgTagThatIsWayTooLongXX")
        Log.d("FourArgTagThatIsWayTooLongX", "m", Throwable(), 1)
        val local = "LocalTagThatIsWayTooLongXX"
        Log.d(local, "m")
        val local3 = "LocalTagThatIsWayTooLongX4"
        if (local3.length > 3) Log.d(local3, "m")
        if (local3.length > 3) { Log.d(local3, "m") }
        if (Log.d(local3, "m") > 3) { }
        val (d1, d2) = Pair("DestructuredTagIsWayTooLong", "")
        Log.d(d1, "m")
        listOf("LambdaParamTagIsWayTooLongXX").forEach { s -> Log.d(s, "m") }
        Log.d(n.toString() + "AAAAAAAAAAAAAAAAAAAAAAAAAA", "m")
        Log.d(p.trim() + "AAAAAAAAAAAAAAAAAAAAAAAAAB", "m")
        Log.d(foo() + "AAAAAAAAAAAAAAAAAAAAAAAAAC", "m")
        Log.d("CCCCCCCCCCCCCCCCCCCCCCCCCCC" + 1, "m")
        Log.d("DDDDDDDDDDDDDDDDDDDDDDDD" + 'c', "m")
        Log.d(1 + 2 + "EEEEEEEEEEEEEEEEEEEEEEEE", "m")
        android.util.Log.d("QualifiedTagThatIsWayTooLong", "m")
        Log.e("TwentyThreeCharsExactly", "m")
        Log.e("TwentyFourCharsExactlyXX", "m")
        Log.e(("ParenthesizedTagThatIsLong"), "m")
        Log.e("""RawTagThatIsWayTooLongXXXX""", "m")
        Log.e("${"Nested"}TagThatIsWayTooLongXXXXX", "m")
        Log.e("${TAG}X", "m")
        Log.e("$TAG2", "m")
        Log.e("$p", "m")
        Log.e("", "m")
        Log.e(p, "m")
        Log.e("Escaped\$DollarTagThatIsLong", "m")
        Log.e("Lone$ DollarTagThatIsWayLong", "m")
        if (TAG2.length > 3) Log.e(TAG2, "m")
        listOf(1).forEach { Log.e("LambdaTagThatIsWayTooLongXX", "m") }
    }
    fun foo() = "x"
}

object Holder {
    const val OTAG = "ObjectTagThatIsWayTooLongXX"
    fun g() {
        Log.d(OTAG, "m")
        Log.d(Holder.OTAG, "m")
    }
}
