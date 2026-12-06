package test.pkg

import android.app.Activity
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.os.UserHandle

class TargetActivity : Activity()

class IntentNullActionCases(private val ctx: Context, private val user: UserHandle) {
    fun badStartActivity() {
        val intent = Intent()
        ctx.startActivity(intent)
    }

    fun badInlineStartActivity() {
        ctx.startActivity(Intent())
    }

    fun badSendBroadcast() {
        val intent = Intent()
        ctx.sendBroadcast(intent)
    }

    fun badSendBroadcastAsUser() {
        val intent = Intent()
        ctx.sendBroadcastAsUser(intent, user)
    }

    fun badChainedExtra() {
        val intent = Intent().putExtra("k", "v")
        ctx.startActivity(intent)
    }

    fun badSetPackageOnly() {
        val intent = Intent()
        intent.setPackage("com.example")
        ctx.startActivity(intent)
    }

    fun badApplyExtra() {
        val intent = Intent().apply {
            putExtra("k", "v")
        }
        ctx.startActivity(intent)
    }

    fun badFqnCtor() {
        val intent = android.content.Intent()
        ctx.startActivity(intent)
    }

    fun badAlsoLaunch() {
        Intent().also { ctx.startActivity(it) }
    }

    fun goodActionCtor() {
        val intent = Intent("com.example.ACTION")
        ctx.startActivity(intent)
    }

    fun goodClassCtor() {
        val intent = Intent(ctx, TargetActivity::class.java)
        ctx.startActivity(intent)
    }

    fun goodCopyCtor(other: Intent) {
        val intent = Intent(other)
        ctx.startActivity(intent)
    }

    fun goodSetAction() {
        val intent = Intent()
        intent.setAction("com.example.ACTION")
        ctx.startActivity(intent)
    }

    fun goodActionProp() {
        val intent = Intent()
        intent.action = "com.example.ACTION"
        ctx.startActivity(intent)
    }

    fun goodSetClass() {
        val intent = Intent()
        intent.setClass(ctx, TargetActivity::class.java)
        ctx.startActivity(intent)
    }

    fun goodSetClassName() {
        val intent = Intent()
        intent.setClassName("test.pkg", "test.pkg.TargetActivity")
        ctx.startActivity(intent)
    }

    fun goodSetComponent(cn: ComponentName) {
        val intent = Intent()
        intent.setComponent(cn)
        ctx.startActivity(intent)
    }

    fun goodComponentProp(cn: ComponentName) {
        val intent = Intent()
        intent.component = cn
        ctx.startActivity(intent)
    }

    fun goodApplyAction() {
        val intent = Intent().apply {
            action = "com.example.ACTION"
        }
        ctx.startActivity(intent)
    }

    fun goodEscaped() {
        val intent = Intent()
        configure(intent)
        ctx.startActivity(intent)
    }

    fun goodNotLaunched() {
        val intent = Intent()
        intent.putExtra("a", 1)
    }

    private fun configure(i: Intent) {
        i.action = "configured"
    }
}
