<?php
// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.

namespace WavePost\Api;

use WavePost\{File, Gateway, NotGiven, Types};

/**
 * @phpstan-import-type Address from Types
 * @phpstan-import-type Call from Types
 * @phpstan-import-type CallWords from Types
 * @phpstan-import-type Calls from Types
 * @phpstan-import-type Current from Types
 * @phpstan-import-type Done from Types
 * @phpstan-import-type Link from Types
 * @phpstan-import-type LiveCall from Types
 * @phpstan-import-type Media from Types
 * @phpstan-import-type Sound from Types
 */
final class Calls
{
    public function __construct(private readonly Gateway $gateway)
    {
    }

    /**
     * Answer a call that is ringing.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $call The id of the call, from the event `call` or from `calls.start`.
     * @param bool|NotGiven $hang_up_after Hang up when the file is over.
     * @param array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}|null|NotGiven $play A sound file to play, at most 10 minutes.
     * @param bool|NotGiven $record_with_consent Record both sides. Set it only when everyone on the call agreed.
     * @param string|null|NotGiven $say Words to speak instead of a file. They need a speech server in the settings.
     * @param 'silence'|'tone'|'client'|NotGiven $sound What the other side hears from the first second.
     * @param bool|NotGiven $video Pictures need a client on both sockets, so `sound` must be `client`.
     * @param string|null|NotGiven $voice The voice for `say`, one of `speech.voices`.
     * @return LiveCall
     */
    public function answer(string $device, string $call, bool|NotGiven $hang_up_after = NotGiven::Value, array|null|NotGiven $play = NotGiven::Value, bool|NotGiven $record_with_consent = NotGiven::Value, string|null|NotGiven $say = NotGiven::Value, string|NotGiven $sound = NotGiven::Value, bool|NotGiven $video = NotGiven::Value, string|null|NotGiven $voice = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/calls/{call}/answer', get_defined_vars());
    }

    /**
     * Read the call this device is in, or was in last.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @return Current
     */
    public function current(string $device): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/calls/current', get_defined_vars());
    }

    /**
     * Delete the recording of a call.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $call The id of the call, from the event `call` or from `calls.start`.
     * @return Done
     */
    public function deleteRecording(string $device, string $call, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/calls/{call}/recording', get_defined_vars());
    }

    /**
     * Read one call and how it ended.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $call The id of the call, from the event `call` or from `calls.start`.
     * @return Call
     */
    public function get(string $device, string $call): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/calls/{call}', get_defined_vars());
    }

    /**
     * End a call, or stop calling before it is answered.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $call The id of the call, from the event `call` or from `calls.start`.
     * @return Done
     */
    public function hangUp(string $device, string $call, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/calls/{call}/hangup', get_defined_vars());
    }

    /**
     * Make a link that starts a call for whoever opens it.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param bool|NotGiven $video A link for calls with pictures.
     * @return Link
     */
    public function link(string $device, bool|NotGiven $video = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/calls/link', get_defined_vars());
    }

    /**
     * List the calls this number got and made, newest first.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string|null|NotGiven $chat Only calls from this person or in this group.
     * @param 'incoming'|'outgoing'|null|NotGiven $direction Only calls that came in, or only those that went out.
     * @param int|null|NotGiven $limit 1 to 500, 50 when left out.
     * @param int|NotGiven $offset How many to leave out from the beginning, for the next page.
     * @return Calls
     */
    public function list(string $device, string|null|NotGiven $chat = NotGiven::Value, string|null|NotGiven $direction = NotGiven::Value, int|null|NotGiven $limit = NotGiven::Value, int|NotGiven $offset = NotGiven::Value): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/calls', get_defined_vars());
    }

    /**
     * Mute or unmute your side of a call.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $call The id of the call, from the event `call` or from `calls.start`.
     * @param bool $muted Whether the other side hears nothing from here.
     * @return LiveCall
     */
    public function mute(string $device, string $call, bool $muted, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PUT', '/v1/devices/{device}/calls/{call}/mute', get_defined_vars());
    }

    /**
     * Play a sound file into a call, or speak words into it.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $call The id of the call, from the event `call` or from `calls.start`.
     * @param array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}|null|NotGiven $file At most 10 minutes. It plays instead of the microphone. Give this or `say`.
     * @param bool|NotGiven $hang_up_after Hang up when the file is over.
     * @param string|null|NotGiven $say Words to speak instead of a file. They need a speech server in the settings.
     * @param string|null|NotGiven $voice The voice for `say`, one of `speech.voices`.
     * @return LiveCall
     */
    public function play(string $device, string $call, array|null|NotGiven $file = NotGiven::Value, bool|NotGiven $hang_up_after = NotGiven::Value, string|null|NotGiven $say = NotGiven::Value, string|null|NotGiven $voice = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/calls/{call}/play', get_defined_vars());
    }

    /**
     * Record both sides of a call as a stereo WAV file, your side left.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $call The id of the call, from the event `call` or from `calls.start`.
     * @param bool $consent True when everyone on the call agreed to the recording.
     * @return LiveCall
     */
    public function record(string $device, string $call, bool $consent, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/calls/{call}/record', get_defined_vars());
    }

    /**
     * Download the recording of a call.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $call The id of the call, from the event `call` or from `calls.start`.
     * @return resource An open stream with the file
     */
    public function recording(string $device, string $call)
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/calls/{call}/recording', get_defined_vars(), file: true);
    }

    /**
     * Decline a call that is ringing.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $call The id of the call, from the event `call` or from `calls.start`.
     * @return Call
     */
    public function reject(string $device, string $call, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/calls/{call}/reject', get_defined_vars());
    }

    /**
     * Call someone. It can play a file or speak words and hang up, or carry the voice of a connected client.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param Address $to
     * @param bool|NotGiven $hang_up_after Hang up when the file is over.
     * @param Media|null|NotGiven $play A sound file that plays once the call is answered, at most 10 minutes.
     * @param bool|NotGiven $record_with_consent Record both sides from the answer on. Set it only when everyone on the call agreed.
     * @param string|null|NotGiven $say Words to speak once the call is answered, instead of a file. They need a speech server in the settings.
     * @param Sound|NotGiven $sound
     * @param bool|NotGiven $video Pictures need a client on both sockets, so `sound` must be `client`.
     * @param string|null|NotGiven $voice The voice for `say`, one of `speech.voices`.
     * @return LiveCall
     */
    public function start(string $device, string $to, bool|NotGiven $hang_up_after = NotGiven::Value, array|File|null|NotGiven $play = NotGiven::Value, bool|NotGiven $record_with_consent = NotGiven::Value, string|null|NotGiven $say = NotGiven::Value, string|NotGiven $sound = NotGiven::Value, bool|NotGiven $video = NotGiven::Value, string|null|NotGiven $voice = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/calls', get_defined_vars());
    }

    /**
     * Stop the file that plays in a call.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $call The id of the call, from the event `call` or from `calls.start`.
     * @return LiveCall
     */
    public function stopPlaying(string $device, string $call, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/calls/{call}/play', get_defined_vars());
    }

    /**
     * Finish a recording and go on with the call.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $call The id of the call, from the event `call` or from `calls.start`.
     * @return LiveCall
     */
    public function stopRecording(string $device, string $call, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/calls/{call}/record/stop', get_defined_vars());
    }

    /**
     * Write down what was said in a recorded call, each side for itself.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $call The id of the call, from the event `call` or from `calls.start`.
     * @param string|null|NotGiven $language The language that is spoken, such as `id`. Found by itself when left out.
     * @return CallWords
     */
    public function words(string $device, string $call, string|null|NotGiven $language = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/calls/{call}/words', get_defined_vars());
    }
}
