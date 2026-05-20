import { useEffect, useRef, useState } from "react";
import { FaPlay, FaPause, FaStop } from "react-icons/fa";

interface AudioPlayerProps {
  entryIndex: number;
  format: string;
  audioUrl: string;
  onClose: () => void;
}

export function AudioPlayer({ entryIndex, format, audioUrl, onClose }: AudioPlayerProps) {
  const audioRef = useRef<HTMLAudioElement>(null);
  const [isPlaying, setIsPlaying] = useState(false);
  const [progress, setProgress] = useState(0);
  const [duration, setDuration] = useState(0);
  const [currentTime, setCurrentTime] = useState(0);

  const togglePlay = () => {
    if (audioRef.current) {
      if (isPlaying) {
        audioRef.current.pause();
      } else {
        audioRef.current.play();
      }
      setIsPlaying(!isPlaying);
    }
  };

  const handleStop = () => {
    if (audioRef.current) {
      audioRef.current.pause();
      audioRef.current.currentTime = 0;
      setIsPlaying(false);
    }
    onClose();
  };

  const handleTimeUpdate = () => {
    if (audioRef.current) {
      setCurrentTime(audioRef.current.currentTime);
      setProgress((audioRef.current.currentTime / audioRef.current.duration) * 100);
    }
  };

  const handleLoadedMetadata = () => {
    if (audioRef.current) {
      setDuration(audioRef.current.duration);
    }
  };

  const handleEnded = () => {
    setIsPlaying(false);
    setProgress(0);
    setCurrentTime(0);
  };

  const handleProgressClick = (e: React.MouseEvent<HTMLDivElement>) => {
    if (audioRef.current) {
      const rect = e.currentTarget.getBoundingClientRect();
      const pos = (e.clientX - rect.left) / rect.width;
      audioRef.current.currentTime = pos * audioRef.current.duration;
    }
  };

  useEffect(() => {
    if (audioRef.current) {
      const playPromise = audioRef.current.play();
      if (playPromise !== undefined) {
        playPromise
          .then(() => setIsPlaying(true))
          .catch(() => setIsPlaying(false));
      }
    }
  }, [audioUrl]);

  const formatTime = (secs: number) => {
    if (isNaN(secs)) return "00:00";
    const m = Math.floor(secs / 60);
    const s = Math.floor(secs % 60);
    return `${m.toString().padStart(2, "0")}:${s.toString().padStart(2, "0")}`;
  };

  return (
    <div className="flex items-center gap-3 px-3 py-1 bg-black/70 backdrop-blur-sm rounded-sm border-l-4 border-bo-orange shadow-[0_0_8px_rgba(0,0,0,0.5)]">
      <audio
        ref={audioRef}
        src={audioUrl}
        onTimeUpdate={handleTimeUpdate}
        onLoadedMetadata={handleLoadedMetadata}
        onEnded={handleEnded}
      />

      <button
        onClick={togglePlay}
        className="w-6 h-6 flex items-center justify-center rounded-full bg-bo-orange text-black hover:bg-bo-orange-glow transition-colors focus:outline-none shadow-sm"
      >
        {isPlaying ? <FaPause size={10} /> : <FaPlay size={10} className="ml-0.5" />}
      </button>

      <div className="flex flex-col min-w-[120px]">
        <div className="text-[10px] font-heading font-bold text-bo-orange leading-none mb-1 tracking-wider">
          🔊 ZOMBIE TRACK #{entryIndex + 1}
        </div>
        <div className="text-[11px] font-mono text-bo-text-dim leading-none flex justify-between gap-2">
          <span className="uppercase">{format}</span>
          <span>{formatTime(currentTime)} / {formatTime(duration)}</span>
        </div>
      </div>

      <div
        className="w-32 h-1.5 bg-black/60 rounded-sm cursor-pointer relative overflow-hidden border border-bo-orange/30"
        onClick={handleProgressClick}
      >
        <div
          className="absolute left-0 top-0 bottom-0 bg-gradient-to-r from-bo-orange to-bo-orange-dark"
          style={{ width: `${progress}%` }}
        />
      </div>

      <button
        onClick={handleStop}
        className="w-5 h-5 flex items-center justify-center text-bo-text-dim hover:text-bo-red transition-colors focus:outline-none"
        title="Detener"
      >
        <FaStop size={10} />
      </button>
    </div>
  );
}