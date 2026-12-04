package app.pkg

import android.content.Context
import android.content.Intent
import android.net.Uri

fun topLevel(ctx: Context, uri: Uri, action: String) {
    val b = Intent(ctx, Context::class.java)
    b.setData(uri)
    b.setType("y")
    val c = Intent(Intent.ACTION_SEND, uri, ctx, Context::class.java)
    c.setType("z")
    val d = Intent(Intent.ACTION_SEND, null, ctx, Context::class.java)
    d.setType("z")
    d.setData(uri)
    val e = Intent()
    e.setData(uri)
    val alias = e
    e.setType("w")
    val g = Intent()
    g.setData(uri)
    g.setType(null)
    g.setType("a", )
}

class Holder {
    val prop = Intent().setData(Uri.EMPTY).setType("x")
}
