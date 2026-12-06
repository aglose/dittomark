package test.pkg

import androidx.fragment.app.Fragment
import androidx.lifecycle.LiveData
import androidx.lifecycle.Observer

fun crossFileObserve(fragment: Fragment, liveData: LiveData<String>) {
    liveData.observe(fragment, Observer { })
}
