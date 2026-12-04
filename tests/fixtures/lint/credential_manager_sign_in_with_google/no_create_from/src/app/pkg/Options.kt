package app.pkg

import android.os.Bundle
import com.google.android.libraries.identity.googleid.GetGoogleIdOption
import com.google.android.libraries.identity.googleid.GetSignInWithGoogleOption
import com.google.android.libraries.identity.googleid.GetSignInWithGoogleOption as Siwg

class Options {
    fun build(bundle: Bundle): List<Any> {
        val o = GetGoogleIdOption.Builder().setServerClientId("x").build()
        val s = GetSignInWithGoogleOption.Builder("x").build()
        val t: GetGoogleIdOption = o
        val c = GetGoogleIdOption::class
        val d = com.google.android.libraries.identity.googleid.GetGoogleIdOption.Builder()
        val e = GetGoogleIdOption.createFrom(bundle)
        val f = GetGoogleIdOption.Companion.createFrom(bundle)
        val g = Siwg.Builder("y")
        val h = com.google.android.libraries.identity.googleid
            .GetSignInWithGoogleOption.createFrom(bundle)
        val i = listOf<GetSignInWithGoogleOption>()
        val j = o is GetGoogleIdOption
        return listOf(o, s, t, c, d, e, f, g, h, i, j)
    }
}

fun GetGoogleIdOption.ext(): GetGoogleIdOption = this
