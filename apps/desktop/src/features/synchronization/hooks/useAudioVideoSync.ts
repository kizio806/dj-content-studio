import { useCallback, useEffect, useRef, useState } from 'react';

function formatSyncPlaybackError(err: unknown, videoErrorCode?: number): string {
  const isUnsupported =
    videoErrorCode === 4 || (err instanceof Error && err.name === 'NotSupportedError');
  if (isUnsupported) {
    return 'Unable to play preview media streams in desktop player. Your system WebView may lack H.264/AAC codec support (on Linux, install gst-libav); FFmpeg render and export are unaffected.';
  }
  return 'Unable to play preview media streams in desktop player.';
}

export function useAudioVideoSync(offsetMs: number, muteCameraAudio: boolean, resetKey?: string) {
  const videoRef = useRef<HTMLVideoElement | null>(null);
  const audioRef = useRef<HTMLAudioElement | null>(null);
  const [isPlaying, setIsPlaying] = useState(false);
  const [currentTime, setCurrentTime] = useState(0);
  const [mediaError, setMediaError] = useState<string | null>(null);

  const isPlayingRef = useRef(isPlaying);
  useEffect(() => {
    isPlayingRef.current = isPlaying;
  }, [isPlaying]);

  useEffect(() => {
    const video = videoRef.current;
    const audio = audioRef.current;
    video?.pause();
    audio?.pause();
    if (video) video.currentTime = 0;
    if (audio) audio.currentTime = 0;
    setIsPlaying(false);
    setCurrentTime(0);
    setMediaError(null);
  }, [resetKey]);

  const syncAudioToVideo = useCallback((videoTimeSec: number, targetOffsetMs: number) => {
    const audio = audioRef.current;
    if (!audio) return;
    const desiredAudioTime = videoTimeSec - targetOffsetMs / 1000;
    if (desiredAudioTime < 0) {
      audio.pause();
      audio.currentTime = 0;
    } else {
      if (Math.abs(audio.currentTime - desiredAudioTime) > 0.04) {
        audio.currentTime = desiredAudioTime;
      }
      if (isPlayingRef.current && audio.paused) {
        void audio.play().catch((err: unknown) => {
          if (
            err instanceof DOMException &&
            (err.name === 'AbortError' || err.name === 'NotAllowedError')
          ) {
            return;
          }
          setMediaError(formatSyncPlaybackError(err));
        });
      }
    }
  }, []);

  useEffect(() => {
    const video = videoRef.current;
    if (!video) return;
    video.muted = muteCameraAudio;
  }, [muteCameraAudio]);

  useEffect(() => {
    const video = videoRef.current;
    if (!video) return;
    syncAudioToVideo(video.currentTime, offsetMs);
  }, [offsetMs, syncAudioToVideo]);

  const togglePlay = async () => {
    const video = videoRef.current;
    const audio = audioRef.current;
    if (!video || !audio) return;

    setMediaError(null);
    try {
      if (video.paused) {
        await video.play();
        const desiredAudioTime = video.currentTime - offsetMs / 1000;
        if (desiredAudioTime >= 0) {
          audio.currentTime = desiredAudioTime;
          await audio.play();
        }
        setIsPlaying(true);
      } else {
        video.pause();
        audio.pause();
        setIsPlaying(false);
      }
    } catch (err) {
      video.pause();
      audio.pause();
      setIsPlaying(false);
      setMediaError(formatSyncPlaybackError(err, video.error?.code));
    }
  };

  const handleSeek = (nextSec: number) => {
    const video = videoRef.current;
    if (!video) return;
    video.currentTime = nextSec;
    setCurrentTime(nextSec);
    syncAudioToVideo(nextSec, offsetMs);
  };

  const handleVideoTimeUpdate = () => {
    if (!videoRef.current) return;
    const t = videoRef.current.currentTime;
    setCurrentTime(t);
    syncAudioToVideo(t, offsetMs);
  };

  const handleVideoEnded = () => {
    audioRef.current?.pause();
    setIsPlaying(false);
  };

  return {
    videoRef,
    audioRef,
    isPlaying,
    currentTime,
    mediaError,
    togglePlay,
    handleSeek,
    handleVideoTimeUpdate,
    handleVideoEnded,
  };
}
