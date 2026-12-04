package app.pkg

import other.pkg.CreatePasswordRequest

fun save(id: String, password: String): Any = CreatePasswordRequest(id, password)
