package com.example.app

class UserRepositoryImpl {
    fun getUser(id: Int): String = "user$id"

    fun setName(n: String, it: Int) = Unit

    fun load(x: Int, ab: Int): Int = x + ab

    fun go() = Unit
}

object CacheUtil {
    fun clear() = Unit
}

class Helper

class Fine {
    fun getter() = 1

    fun get() = 2

    fun compute(value: Int, y: Int): Int = value + y
}

interface ServiceHelper
