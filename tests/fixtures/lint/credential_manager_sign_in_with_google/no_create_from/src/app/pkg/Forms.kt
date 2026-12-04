package app.pkg

import com.google.android.libraries.identity.googleid.GetGoogleIdOption
import com.google.android.libraries.identity.googleid.GetSignInWithGoogleOption.Builder as SB
import com.google.android.libraries.identity.googleid.GetSignInWithGoogleOption.Companion as SC

fun forms(x: Any): List<Any> = listOf(
    GetGoogleIdOption("a", null, true, null, null, false, false),
    ::GetGoogleIdOption,
    GetGoogleIdOption,
    GetGoogleIdOption.Builder::class,
    GetGoogleIdOption.Companion,
    x is GetGoogleIdOption,
    SB("x"),
    SC,
    (GetGoogleIdOption).toString(),
    GetGoogleIdOption?.toString() ?: "",
    GetGoogleIdOption::createFrom,
    probeLabel@ GetGoogleIdOption,
)
