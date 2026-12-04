package test.pkg

import android.app.Activity
import android.os.Bundle
import android.view.Menu
import android.view.View

class MainActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.ids)
        findViewById<View>(R.id.used_in_code).setTag(R.id.used_id_tag, null)
    }

    override fun onCreateOptionsMenu(menu: Menu): Boolean {
        menuInflater.inflate(R.menu.main_menu, menu)
        return menu.findItem(R.id.menu_used) != null
    }
}
