package test.pkg

import android.app.Activity
import android.content.Context
import android.view.View

open class BaseActivity : Activity()

class MySplashScreen : Activity()
class CustomSplashActivity : BaseActivity()
class LaunchScreenView(ctx: Context) : View(ctx)
class MyLaunchActivity : Activity()
class splashscreenLower : Activity()
class SplashHelper
class NormalActivity : Activity()
