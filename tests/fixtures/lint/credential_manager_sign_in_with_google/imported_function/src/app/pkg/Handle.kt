package app.pkg

import android.os.Bundle
import com.google.android.libraries.identity.googleid.GoogleIdTokenCredential.Companion.createFrom

fun handle(data: Bundle): String = createFrom(data).idToken
