package app.pkg

import androidx.credentials.*

fun save(id: String, password: String): Any = CreatePasswordRequest(id, password)
