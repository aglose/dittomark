package test.pkg

import android.annotation.SuppressLint
import android.app.Activity
import android.app.Application
import android.app.Service
import android.content.BroadcastReceiver
import android.content.ContentProvider
import android.content.ContentValues
import android.content.Context
import android.content.Intent
import android.database.Cursor
import android.net.Uri
import android.os.IBinder

// Registered components (should NOT report)
class RegisteredApp : Application()
class RegisteredActivity : Activity()
class FullyQualifiedActivity : Activity()
class ShortActivity : Activity()

class RegisteredService : Service() {
    override fun onBind(intent: Intent?): IBinder? = null
}

class RegisteredProvider : ContentProvider() {
    override fun onCreate(): Boolean = true
    override fun query(u: Uri, p: Array<out String>?, s: String?, a: Array<out String>?, o: String?): Cursor? = null
    override fun getType(u: Uri): String? = null
    override fun insert(u: Uri, v: ContentValues?): Uri? = null
    override fun delete(u: Uri, s: String?, a: Array<out String>?): Int = 0
    override fun update(u: Uri, v: ContentValues?, s: String?, a: Array<out String>?): Int = 0
}

// Registered under wrong tag (<activity> instead of <service>) - check lint behavior
class WrongTagService : Service() {
    override fun onBind(intent: Intent?): IBinder? = null
}

// Unregistered components (SHOULD report)
class UnregisteredActivity : Activity()

abstract class AbstractBaseActivity : Activity()
class ConcreteSubActivity : AbstractBaseActivity()

class UnregisteredService : Service() {
    override fun onBind(intent: Intent?): IBinder? = null
}

class UnregisteredProvider : ContentProvider() {
    override fun onCreate(): Boolean = true
    override fun query(u: Uri, p: Array<out String>?, s: String?, a: Array<out String>?, o: String?): Cursor? = null
    override fun getType(u: Uri): String? = null
    override fun insert(u: Uri, v: ContentValues?): Uri? = null
    override fun delete(u: Uri, s: String?, a: Array<out String>?): Int = 0
    override fun update(u: Uri, v: ContentValues?, s: String?, a: Array<out String>?): Int = 0
}

class UnregisteredApp : Application()

// BroadcastReceiver should NOT report
class UnregisteredReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context?, intent: Intent?) {}
}

// Top-level private class (package-private in JVM) - check lint behavior
private class TopLevelPrivateActivity : Activity()

// Nested classes
class Outer {
    class RegisteredInner : Activity()
    class DotRegisteredInner : Activity()
    class UnregisteredNestedActivity : Activity()
    private class PrivateNestedActivity : Activity()
    abstract class AbstractNestedActivity : Activity()
    inner class UnregisteredInnerActivity : Activity()
}

// Object declaration extending Activity - check lint behavior
object ObjectActivity : Activity()

// Suppressed
@SuppressLint("Registered")
class SuppressedActivity : Activity()

@Suppress("Registered")
class KotlinSuppressedActivity : Activity()

// Anonymous object and non-component class
class PlainHelper {
    fun makeAnon(): Activity = object : Activity() {}
}
