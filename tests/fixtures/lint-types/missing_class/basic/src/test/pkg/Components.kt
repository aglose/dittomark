@file:Suppress("DEPRECATION")

package test.pkg

import android.app.Activity
import android.app.Application
import android.app.Fragment
import android.app.Service
import android.content.BroadcastReceiver
import android.content.ContentProvider
import android.content.ContentValues
import android.content.Context
import android.content.Intent
import android.database.Cursor
import android.net.Uri
import android.os.IBinder
import android.util.AttributeSet
import android.view.View
import javax.inject.Inject

class GoodApp : Application()
class GoodAct : Activity()
abstract class AbstractAct : Activity()
sealed class SealedAct : Activity()
internal class InternalAct : Activity()
class DefaultArgAct(val x: Int = 1) : Activity()
class OverloadsAct @JvmOverloads constructor(val x: Int = 1) : Activity()
class InternalCtorAct internal constructor() : Activity()
open class ProtectedCtorAct protected constructor() : Activity()
class InjectAct @Inject constructor(x: Int) : Activity()

class PrivateCtorAct private constructor() : Activity()
class ArgCtorAct(x: Int) : Activity()
class ArgCtorSuppressed(x: Int) : Activity()
object ObjAct
enum class EnumAct { ONE }
annotation class Annot
interface IfaceAct

class Holder {
    companion object
    class NestedAct : Activity()
    class NestedSepSuppressed : Activity()
    inner class InnerAct : Activity()
    private class PrivateNested : Activity()
    class Nested {
        class Deeper : Activity()
    }
}

class GoodService : Service() {
    override fun onBind(intent: Intent?): IBinder? = null
}
class GoodReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context?, intent: Intent?) {}
}
class GoodProvider : ContentProvider() {
    override fun onCreate(): Boolean = true
    override fun query(u: Uri, p: Array<out String>?, s: String?, sa: Array<out String>?, so: String?): Cursor? = null
    override fun getType(u: Uri): String? = null
    override fun insert(u: Uri, v: ContentValues?): Uri? = null
    override fun delete(u: Uri, s: String?, sa: Array<out String>?): Int = 0
    override fun update(u: Uri, v: ContentValues?, s: String?, sa: Array<out String>?): Int = 0
}

class NotAnAct
class NotAService
class NotAReceiver
class NotAProvider
class DupAct

class GoodView(c: Context, a: AttributeSet?) : View(c, a)
class NotAView(c: Context, a: AttributeSet?)
class NotAView2(c: Context, a: AttributeSet?)
class GoodFrag : Fragment()
class NotAFrag
class NotAFrag2
class NotADrawable
class NotATrans
class NotAPathMotion
