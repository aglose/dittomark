package app.pkg

import androidx.credentials.CreatePasswordRequest

fun save(id: String, password: String) = CreatePasswordRequest(id, password)
