package com.example.livedata

import android.annotation.SuppressLint
import androidx.lifecycle.MutableLiveData

class CustomStringLiveData : MutableLiveData<String>()
class CustomNullableLiveData : MutableLiveData<String?>()
class SubCustomLiveData : CustomStringLiveData()
class GenericLiveData<T> : MutableLiveData<T>()

fun nullableReturn(): String? = null
fun nonNullReturn(): String = "ok"
suspend fun suspendNullable(): String? = null

class ViewModelSample {
    val nonNullField = MutableLiveData<String>()
    val nonNullTypedField: MutableLiveData<String> = MutableLiveData()
    val nullableField = MutableLiveData<String?>()
    val nullableTypedField: MutableLiveData<String?> = MutableLiveData()
    val customField = CustomStringLiveData()
    val customNullableField = CustomNullableLiveData()
    val subCustomField = SubCustomLiveData()
    val nullableProp: String? = null

    fun testFields(nullableParam: String?, nonNullParam: String) {
        // Direct null literal
        nonNullField.value = null
        nonNullField.setValue(null)
        nonNullField.postValue(null)

        nonNullTypedField.value = null
        nonNullTypedField.postValue(null)

        // Nullable expressions
        nonNullField.value = nullableParam
        nonNullField.setValue(nullableReturn())
        nonNullField.postValue(nullableProp)

        // Non-null expressions (should NOT report)
        nonNullField.value = "ok"
        nonNullField.value = nonNullParam
        nonNullField.setValue(nonNullReturn())
        nonNullField.value = nullableParam!!
        nonNullField.value = nullableParam ?: "default"

        // Smart cast (should NOT report)
        if (nullableParam != null) {
            nonNullField.value = nullableParam
            nonNullField.postValue(nullableParam)
        }

        // Nullable LiveData (should NOT report)
        nullableField.value = null
        nullableField.value = nullableParam
        nullableTypedField.value = null

        // Custom LiveData subclasses
        customField.value = null
        customField.postValue(nullableParam)
        customNullableField.value = null
        subCustomField.value = null

        // Safe call / if-else nullable expression
        nonNullField.value = nullableParam?.trim()
        nonNullField.value = if (nonNullParam.isEmpty()) null else "x"

        // Local variables
        val localExplicit = MutableLiveData<String>()
        localExplicit.value = null
        localExplicit.postValue(nullableParam)

        val localTyped: MutableLiveData<String> = MutableLiveData()
        localTyped.value = null

        val localNullable = MutableLiveData<String?>()
        localNullable.value = null
    }

    fun testParam(paramLd: MutableLiveData<String>, nullableParam: String?) {
        paramLd.value = null
        paramLd.postValue(nullableParam)
    }

    fun <T> testGeneric(genericLd: MutableLiveData<T>, value: T) {
        genericLd.value = null
        genericLd.value = value
    }

    fun <T> testNestedGeneric(genericLd: MutableLiveData<List<T>>) {
        genericLd.value = null
    }

    suspend fun testSuspend() {
        nonNullField.value = suspendNullable()
    }

    @SuppressLint("NullSafeMutableLiveData")
    fun testSuppressed() {
        nonNullField.value = null
    }
}
