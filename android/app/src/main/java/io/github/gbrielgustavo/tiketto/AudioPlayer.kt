package io.github.gbrielgustavo.tiketto

import android.content.Context
import android.media.AudioAttributes
import android.media.MediaPlayer
import android.media.SoundPool
import android.net.Uri
import java.io.File

class AudioPlayer(private val context: Context) {
    private val soundPool: SoundPool
    private val tickMechId: Int
    private val tockMechId: Int
    private val tickWoodId: Int
    private val tockWoodId: Int

    private var loopPlayer: MediaPlayer? = null
    private var activeLoopId: String? = null

    init {
        val attrs = AudioAttributes.Builder()
            .setUsage(AudioAttributes.USAGE_MEDIA)
            .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
            .build()
        soundPool = SoundPool.Builder()
            .setMaxStreams(4)
            .setAudioAttributes(attrs)
            .build()

        tickMechId = soundPool.load(context, R.raw.tick_mechanical, 1)
        tockMechId = soundPool.load(context, R.raw.tock_mechanical, 1)
        tickWoodId = soundPool.load(context, R.raw.tick_wood, 1)
        tockWoodId = soundPool.load(context, R.raw.tock_wood, 1)
    }

    private fun customFile(id: String): File? {
        if (!id.startsWith("custom:")) return null
        val name = id.removePrefix("custom:")
        val f = File(File(context.filesDir, "custom_sounds"), name)
        return if (f.exists()) f else null
    }

    private fun isLoopSound(id: String): Boolean = id.startsWith("custom:tick_")

    fun syncLoop(shouldPlay: Boolean, soundId: String, volume: Float, muted: Boolean) {
        if (!shouldPlay || muted || volume <= 0.001f || !isLoopSound(soundId)) {
            stopLoop()
            return
        }
        if (activeLoopId == soundId && loopPlayer != null) {
            loopPlayer?.setVolume(volume, volume)
            return
        }
        stopLoop()
        val file = customFile(soundId) ?: return
        loopPlayer = MediaPlayer.create(context, Uri.fromFile(file))?.apply {
            isLooping = true
            setVolume(volume, volume)
            start()
        }
        activeLoopId = soundId
    }

    fun stopLoop() {
        loopPlayer?.let {
            try {
                if (it.isPlaying) it.stop()
                it.release()
            } catch (_: Exception) {
            }
        }
        loopPlayer = null
        activeLoopId = null
    }

    fun playTick(soundId: String, evenSecond: Boolean, volume: Float, muted: Boolean) {
        if (muted || volume <= 0.001f || soundId == "builtin:none" || isLoopSound(soundId)) return
        val id = when (soundId) {
            "builtin:wood" -> if (evenSecond) tickWoodId else tockWoodId
            else -> if (evenSecond) tickMechId else tockMechId
        }
        soundPool.play(id, volume, volume, 1, 0, 1.0f)
    }

    fun playBell(soundId: String, volume: Float, muted: Boolean) {
        if (muted || volume <= 0.001f) return
        val custom = customFile(soundId)
        val player = if (custom != null) {
            MediaPlayer.create(context, Uri.fromFile(custom))
        } else {
            val resId = if (soundId == "builtin:soft") R.raw.bell_soft else R.raw.bell_classic
            MediaPlayer.create(context, resId)
        }
        player?.apply {
            setVolume(volume, volume)
            setOnCompletionListener { it.release() }
            start()
        }
    }

    fun release() {
        stopLoop()
        soundPool.release()
    }
}
