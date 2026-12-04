package app.pkg

import android.os.Bundle
import com.google.android.libraries.identity.googleid.GoogleIdTokenCredential

fun handle(data: Bundle): String = with(GoogleIdTokenCredential) { createFrom(data).idToken }
