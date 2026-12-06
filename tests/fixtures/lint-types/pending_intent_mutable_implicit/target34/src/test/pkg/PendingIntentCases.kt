package test.pkg

import android.app.Activity
import android.app.PendingIntent
import android.content.ComponentName
import android.content.Context
import android.content.Intent

class TargetActivity : Activity()

class PendingIntentCases(private val ctx: Context) {
    fun badActivity() {
        PendingIntent.getActivity(ctx, 0, Intent("test.ACTION"), PendingIntent.FLAG_MUTABLE)
    }

    fun badBroadcastWithUpdateCurrent() {
        PendingIntent.getBroadcast(
            ctx,
            0,
            Intent(),
            PendingIntent.FLAG_MUTABLE or PendingIntent.FLAG_UPDATE_CURRENT
        )
    }

    fun badService() {
        PendingIntent.getService(ctx, 0, Intent(), PendingIntent.FLAG_MUTABLE)
    }

    fun badActivitiesArrayOf() {
        PendingIntent.getActivities(ctx, 0, arrayOf(Intent("test.ACTION")), PendingIntent.FLAG_MUTABLE)
    }

    fun badLocalVar() {
        val intent = Intent("test.ACTION")
        PendingIntent.getActivity(ctx, 0, intent, PendingIntent.FLAG_MUTABLE)
    }

    fun badResetComponentToNull() {
        val intent = Intent(ctx, TargetActivity::class.java)
        intent.setComponent(null)
        PendingIntent.getActivity(ctx, 0, intent, PendingIntent.FLAG_MUTABLE)
    }

    fun badApplyExtra() {
        val intent = Intent("test.ACTION").apply {
            putExtra("k", "v")
        }
        PendingIntent.getActivity(ctx, 0, intent, PendingIntent.FLAG_MUTABLE)
    }

    fun badChainedExtra() {
        PendingIntent.getActivity(ctx, 0, Intent("test.ACTION").putExtra("k", "v"), PendingIntent.FLAG_MUTABLE)
    }

    fun badArrayOfNulls() {
        val intents = arrayOfNulls<Intent>(2)
        intents[0] = Intent(ctx, TargetActivity::class.java)
        intents[1] = Intent("test.ACTION")
        PendingIntent.getActivities(ctx, 0, intents, PendingIntent.FLAG_MUTABLE)
    }

    fun badWithScope() {
        val intent = with(Intent("test.ACTION")) {
            putExtra("k", "v")
        }
        PendingIntent.getActivity(ctx, 0, intent, PendingIntent.FLAG_MUTABLE)
    }

    fun badCopyCtor(other: Intent) {
        PendingIntent.getActivity(ctx, 0, Intent(other), PendingIntent.FLAG_MUTABLE)
    }

    fun goodImmutable() {
        PendingIntent.getActivity(ctx, 0, Intent("test.ACTION"), PendingIntent.FLAG_IMMUTABLE)
    }

    fun goodNoCreate() {
        PendingIntent.getActivity(
            ctx,
            0,
            Intent("test.ACTION"),
            PendingIntent.FLAG_MUTABLE or PendingIntent.FLAG_NO_CREATE
        )
    }

    fun goodAllowUnsafe() {
        PendingIntent.getActivity(
            ctx,
            0,
            Intent("test.ACTION"),
            PendingIntent.FLAG_MUTABLE or PendingIntent.FLAG_ALLOW_UNSAFE_IMPLICIT_INTENT
        )
    }

    fun goodExplicitCtor() {
        PendingIntent.getActivity(ctx, 0, Intent(ctx, TargetActivity::class.java), PendingIntent.FLAG_MUTABLE)
    }

    fun goodChainedSetPackage() {
        PendingIntent.getActivity(ctx, 0, Intent("test.ACTION").setPackage("test.pkg"), PendingIntent.FLAG_MUTABLE)
    }

    fun goodChainedSetComponent(cn: ComponentName) {
        PendingIntent.getActivity(ctx, 0, Intent("test.ACTION").setComponent(cn), PendingIntent.FLAG_MUTABLE)
    }

    fun goodChainedSetClass() {
        PendingIntent.getActivity(ctx, 0, Intent("test.ACTION").setClass(ctx, TargetActivity::class.java), PendingIntent.FLAG_MUTABLE)
    }

    fun goodChainedSetClassName() {
        PendingIntent.getActivity(ctx, 0, Intent("test.ACTION").setClassName("test.pkg", "test.pkg.TargetActivity"), PendingIntent.FLAG_MUTABLE)
    }

    fun goodLocalSetPackage() {
        val intent = Intent("test.ACTION")
        intent.setPackage("test.pkg")
        PendingIntent.getActivity(ctx, 0, intent, PendingIntent.FLAG_MUTABLE)
    }

    fun goodLocalPackageProp() {
        val intent = Intent("test.ACTION")
        intent.`package` = "test.pkg"
        PendingIntent.getActivity(ctx, 0, intent, PendingIntent.FLAG_MUTABLE)
    }

    fun goodEscaped() {
        val intent = Intent("test.ACTION")
        helper(intent)
        PendingIntent.getActivity(ctx, 0, intent, PendingIntent.FLAG_MUTABLE)
    }

    fun goodParam(intent: Intent) {
        PendingIntent.getActivity(ctx, 0, intent, PendingIntent.FLAG_MUTABLE)
    }

    private fun helper(i: Intent) {
        i.setPackage("test.pkg")
    }
}
