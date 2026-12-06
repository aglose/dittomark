package test.pkg

import android.animation.AnimatorSet
import android.animation.ObjectAnimator
import android.animation.PropertyValuesHolder
import android.animation.ValueAnimator
import android.annotation.SuppressLint
import android.content.ContentProvider
import android.content.ContentProviderClient
import android.content.ContentResolver
import android.content.Context
import android.content.res.Resources
import android.content.res.TypedArray
import android.database.Cursor
import android.database.sqlite.SQLiteDatabase
import android.graphics.SurfaceTexture
import android.net.Uri
import android.os.Parcel
import android.util.AttributeSet
import android.view.MotionEvent
import android.view.Surface
import android.view.VelocityTracker
import android.view.View

class RecycleCases(
    private val context: Context,
    private val resources: Resources,
    private val resolver: ContentResolver,
    private val db: SQLiteDatabase,
    private val provider: ContentProvider,
    private val client: ContentProviderClient,
    private val uri: Uri,
    private val attrs: AttributeSet,
    private val view: View,
) {
    private var savedTypedArray: TypedArray? = null
    private val cursorArray = arrayOfNulls<Cursor>(1)

    // --- Positive cases: missing recycle/close/release/start ---

    fun badTypedArray(resIds: IntArray) {
        val a = context.obtainStyledAttributes(attrs, resIds)
        a.getString(0)

        val b = resources.obtainAttributes(attrs, resIds)
        b.getInt(0, 0)

        val c = resources.obtainTypedArray(0)
        c.length()
    }

    fun badMotionEventAndParcelAndVelocity(ev: MotionEvent) {
        val m1 = MotionEvent.obtain(ev)
        m1.action

        val m2 = MotionEvent.obtainNoHistory(ev)
        m2.action

        val p = Parcel.obtain()
        p.writeInt(1)

        val vt = VelocityTracker.obtain()
        vt.clear()
    }

    fun badContentProviderClient() {
        val c1 = resolver.acquireContentProviderClient(uri)
        c1?.toString()

        val c2 = resolver.acquireUnstableContentProviderClient(uri)
        c2?.toString()
    }

    fun badCursors() {
        val c1 = db.query("t", null, null, null, null, null, null)
        c1.moveToFirst()

        val c2 = db.rawQuery("SELECT 1", null)
        c2.count

        val c3 = resolver.query(uri, null, null, null, null)
        c3?.moveToFirst()

        val c4 = provider.query(uri, null, null, null, null)
        c4?.moveToFirst()

        val c5 = client.query(uri, null, null, null, null)
        c5?.moveToFirst()
    }

    fun badFileDescriptorsAndStreams() {
        val afd1 = resolver.openAssetFileDescriptor(uri, "r")
        afd1?.length

        val afd2 = resolver.openTypedAssetFileDescriptor(uri, "*/*", null)
        afd2?.length

        val afd3 = client.openAssetFile(uri, "r")
        afd3?.length

        val afd4 = client.openTypedAssetFile(uri, "*/*", null, null)
        afd4?.length

        val pfd1 = resolver.openFileDescriptor(uri, "r")
        pfd1?.statSize

        val pfd2 = client.openFile(uri, "r")
        pfd2?.statSize

        val ins = resolver.openInputStream(uri)
        ins?.read()

        val outs = resolver.openOutputStream(uri)
        outs?.write(1)
    }

    fun badSurfaceAndSurfaceTexture() {
        val st = SurfaceTexture(0)
        st.updateTexImage()

        val s = Surface(st)
        s.isValid
    }

    fun badAnimators(pvh: PropertyValuesHolder) {
        ValueAnimator.ofInt(0, 100).setDuration(100)
        ValueAnimator.ofFloat(0f, 1f).setDuration(100)
        ValueAnimator.ofArgb(0, 1).setDuration(100)
        ValueAnimator.ofPropertyValuesHolder(pvh).setDuration(100)
        ObjectAnimator.ofInt(view, "alpha", 0, 1).setDuration(100)
        ObjectAnimator.ofFloat(view, "alpha", 0f, 1f).setDuration(100)
        val va = ValueAnimator()
        va.duration = 100
        val oa = ObjectAnimator()
        oa.duration = 100
        val set = AnimatorSet()
        set.duration = 100
    }

    // --- Negative cases: properly recycled / closed / released / started / escaped ---

    fun goodRecycled(resIds: IntArray, ev: MotionEvent) {
        val a = context.obtainStyledAttributes(attrs, resIds)
        a.getString(0)
        a.recycle()

        val m = MotionEvent.obtain(ev)
        m.recycle()

        val p = Parcel.obtain()
        p.recycle()

        val vt = VelocityTracker.obtain()
        vt.recycle()

        val cpc1 = resolver.acquireContentProviderClient(uri)
        cpc1?.release()

        val cpc2 = resolver.acquireContentProviderClient(uri)
        cpc2?.close()

        val cur = db.rawQuery("SELECT 1", null)
        cur.close()

        db.rawQuery("SELECT 1", null).use { it.count }

        val afd = resolver.openAssetFileDescriptor(uri, "r")
        afd?.close()

        val afdStream = resolver.openAssetFileDescriptor(uri, "r")
        afdStream?.createInputStream()?.close()

        val pfd = resolver.openFileDescriptor(uri, "r")
        pfd?.closeWithError("err")

        val ins = resolver.openInputStream(uri)
        ins?.use { it.read() }

        val st = SurfaceTexture(0)
        val s = Surface(st)
        s.release()
        st.release()

        ValueAnimator.ofInt(0, 100).setDuration(100).start()
        ObjectAnimator.ofFloat(view, "alpha", 0f, 1f).apply {
            duration = 200
            start()
        }
        val anim = ValueAnimator.ofFloat(0f, 1f)
        val set = AnimatorSet()
        set.play(anim)
        set.start()
    }

    fun goodEscapes(resIds: IntArray): TypedArray {
        val fieldArr = context.obtainStyledAttributes(attrs, resIds)
        savedTypedArray = fieldArr

        val cur = db.rawQuery("SELECT 1", null)
        cursorArray[0] = cur

        val passed = Parcel.obtain()
        consumeParcel(passed)

        val detached = resolver.openFileDescriptor(uri, "r")?.detachFd()
        consumeInt(detached)

        return context.obtainStyledAttributes(attrs, resIds)
    }

    fun goodScopeFunctions(resIds: IntArray) {
        context.obtainStyledAttributes(attrs, resIds).apply {
            getString(0)
            recycle()
        }
        Parcel.obtain().also {
            it.writeInt(42)
            it.recycle()
        }
        with(VelocityTracker.obtain()) {
            recycle()
        }
        db.rawQuery("SELECT 1", null).let { c ->
            c.close()
        }
    }

    fun badMotionEventCopy(ev: MotionEvent) {
        val m1 = MotionEvent.obtain(ev)
        val m2 = MotionEvent.obtain(m1)
        m2.recycle()
        // m1 is NOT escaped by MotionEvent.obtain(m1), so m1 should still warn!
    }

    @SuppressLint("Recycle")
    fun suppressed(resIds: IntArray) {
        context.obtainStyledAttributes(attrs, resIds)
        db.rawQuery("SELECT 1", null)
    }

    private fun consumeParcel(p: Parcel) {}
    private fun consumeInt(x: Int?) {}
}
