package test.pkg

import android.widget.RemoteViews

class A {
    fun f(pkg: String) {
        val a = RemoteViews(pkg, R.layout.ok)
        val b = RemoteViews(pkg, R.layout.bad)
        val c = RemoteViews(pkg, test.pkg.R.layout.bad)
        val d = RemoteViews(pkg, android.R.layout.bad)
        val e = RemoteViews(pkg, R.drawable.bad)
        val g = RemoteViews(pkg, R.layout.checks)
        val h = RemoteViews(pkg, R.layout.missing)
        val i = android.widget.RemoteViews(pkg,
            R.layout.bad)
        val j = RemoteViews(pkg, R.layout.bad, 3)
        val k = RemoteViews(pkg, (R.layout.bad))
        val l = RemoteViews(R.layout.bad, pkg)
        val m = RemoteViews(pkg, R.layout.qualified)
    }
}
