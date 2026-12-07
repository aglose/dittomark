package com.example

import android.annotation.SuppressLint
import android.app.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.OutlinedButton
import com.example.ds.DsButton
import com.example.ds.Text

fun Home(context: Any) {
    Button(onClick = {}) { Text("ok") }
    OutlinedButton(onClick = {}) {}
    DsButton(onClick = {}) {}
    AlertDialog.Builder(context).show()
}

@SuppressLint("DesignSystemComposable")
fun Legacy() {
    Button(onClick = {}) {}
}

class Toolbar {
    // A member of another class, of the same name.
    fun Button(onClick: () -> Unit) {}

    fun render() {
        Button {}
    }
}

fun unresolved() {
    // Not imported, not declared anywhere: the resolver cannot tell, so nothing is said.
    Snackbar("x")
}
