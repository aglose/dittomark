package test.pkg

class RemoteViews(a: String, b: Int)

fun g(pkg: String) = RemoteViews(pkg, R.layout.bad)
