package app.pkg

import android.os.Bundle
import com.google.android.libraries.identity.googleid.GetGoogleIdOption
import com.google.android.libraries.identity.googleid.GoogleIdTokenCredential

object Factory {
    fun createFrom(data: Bundle): Any = data
}

fun handle(data: Bundle): Any = listOf(
    Factory.createFrom(data),
    GetGoogleIdOption.createFrom(data),
    GoogleIdTokenCredential.TYPE_GOOGLE_ID_TOKEN_CREDENTIAL,
)
