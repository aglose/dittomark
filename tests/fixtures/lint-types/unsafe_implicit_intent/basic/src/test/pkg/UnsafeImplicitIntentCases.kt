package test.pkg

import android.app.Activity
import android.content.BroadcastReceiver
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.os.UserHandle

class InternalActivity : Activity()

const val CONST_INTERNAL_ACT = "test.pkg.INTERNAL_ACT"

class UnsafeImplicitIntentCases(
    private val ctx: Context,
    private val user: UserHandle,
    private val receiver: BroadcastReceiver
) {
    fun registerDynamicReceivers() {
        ctx.registerReceiver(receiver, IntentFilter("test.pkg.DYN_RCV"), Context.RECEIVER_NOT_EXPORTED)
        val filter = IntentFilter()
        filter.addAction("test.pkg.DYN_ADD")
        ctx.registerReceiver(receiver, filter, Context.RECEIVER_NOT_EXPORTED)
        ctx.registerReceiver(receiver, IntentFilter("test.pkg.DYN_EXP"), Context.RECEIVER_EXPORTED)
        ctx.registerReceiver(receiver, IntentFilter(Intent.ACTION_BOOT_COMPLETED), Context.RECEIVER_NOT_EXPORTED)
    }

    fun badManifestActivity() {
        ctx.startActivity(Intent("test.pkg.INTERNAL_ACT"))
    }

    fun badSetAction() {
        val intent = Intent()
        intent.setAction("test.pkg.INTERNAL_ACT")
        ctx.startActivity(intent)
    }

    fun badActionProp() {
        val intent = Intent()
        intent.action = "test.pkg.INTERNAL_ACT"
        ctx.startActivity(intent)
    }

    fun badDefaultExported() {
        ctx.startActivity(Intent("test.pkg.DEFAULT_ACT"))
    }

    fun badMultiComponent() {
        ctx.startActivity(Intent("test.pkg.MULTI_ACT"))
    }

    fun badConstAction() {
        ctx.startActivity(Intent(CONST_INTERNAL_ACT))
    }

    fun badManifestReceiver() {
        ctx.sendBroadcast(Intent("test.pkg.INTERNAL_RCV"))
    }

    fun badManifestReceiverAsUser() {
        ctx.sendBroadcastAsUser(Intent("test.pkg.INTERNAL_RCV"), user)
    }

    fun badDynamicReceiver() {
        ctx.sendBroadcast(Intent("test.pkg.DYN_RCV"))
    }

    fun badDynamicReceiverAddAction() {
        ctx.sendBroadcast(Intent("test.pkg.DYN_ADD"))
    }

    fun goodExportedActivity() {
        ctx.startActivity(Intent("test.pkg.EXPORTED_ACT"))
    }

    fun goodWrongComponentType() {
        ctx.sendBroadcast(Intent("test.pkg.INTERNAL_ACT"))
        ctx.startActivity(Intent("test.pkg.INTERNAL_RCV"))
    }

    fun goodExplicitPackage() {
        val intent = Intent("test.pkg.INTERNAL_ACT")
        intent.setPackage("test.pkg")
        ctx.startActivity(intent)
    }

    fun goodExplicitPackageProp() {
        val intent = Intent("test.pkg.INTERNAL_ACT")
        intent.`package` = "test.pkg"
        ctx.startActivity(intent)
    }

    fun goodExplicitClass() {
        val intent = Intent("test.pkg.INTERNAL_ACT")
        intent.setClass(ctx, InternalActivity::class.java)
        ctx.startActivity(intent)
    }

    fun goodExplicitClassName() {
        val intent = Intent("test.pkg.INTERNAL_ACT")
        intent.setClassName("test.pkg", "test.pkg.InternalActivity")
        ctx.startActivity(intent)
    }

    fun goodExplicitComponent(cn: ComponentName) {
        val intent = Intent("test.pkg.INTERNAL_ACT")
        intent.setComponent(cn)
        ctx.startActivity(intent)
    }

    fun goodExplicitCtor() {
        ctx.startActivity(Intent(ctx, InternalActivity::class.java))
    }

    fun goodDynamicExported() {
        ctx.sendBroadcast(Intent("test.pkg.DYN_EXP"))
    }

    fun goodProtectedBroadcast() {
        ctx.sendBroadcast(Intent(Intent.ACTION_BOOT_COMPLETED))
    }

    fun goodServiceIgnored() {
        ctx.startActivity(Intent("test.pkg.INTERNAL_SVC"))
    }
}
