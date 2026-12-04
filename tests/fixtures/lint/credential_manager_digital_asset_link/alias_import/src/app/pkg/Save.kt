package app.pkg

import androidx.credentials.CreatePasswordRequest as Cpr

fun save(id: String, password: String) = Cpr(id, password)
