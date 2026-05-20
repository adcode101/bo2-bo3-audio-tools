import { useEffect, useRef, useState, useCallback } from "react";

export function useBackgroundMusic() {
    const audioRef = useRef<HTMLAudioElement | null>(null);
    const [isPlaying, setIsPlaying] = useState(true);
    const [volume, setVolume] = useState(0.8); // 100% inicial
    const fadeIntervalRef = useRef<number | null>(null);

    // Inicializar audio
    useEffect(() => {
        const audio = new Audio("/audio.mp3"); // Asegúrate de que el archivo existe en public/
        audio.loop = true;
        audio.volume = volume;
        audio.play().catch(e => console.log("Autoplay bloqueado, el usuario debe interactuar", e));
        audioRef.current = audio;
        setIsPlaying(true);

        return () => {
            if (fadeIntervalRef.current) clearInterval(fadeIntervalRef.current);
            if (audioRef.current) {
                audioRef.current.pause();
                audioRef.current = null;
            }
        };
    }, []);

    // Función para fade de volumen (actualiza el estado también)
    const fadeVolume = useCallback((targetVolume: number, durationMs: number = 1000) => {
        if (!audioRef.current) return;
        if (fadeIntervalRef.current) clearInterval(fadeIntervalRef.current);

        const startVolume = audioRef.current.volume;
        const diff = targetVolume - startVolume;
        const steps = 20;
        const stepTime = durationMs / steps;
        let step = 0;

        fadeIntervalRef.current = window.setInterval(() => {
            step++;
            const newVol = startVolume + (diff * step / steps);
            const clampedVol = Math.min(1, Math.max(0, newVol));
            if (audioRef.current) audioRef.current.volume = clampedVol;
            // Actualizar el estado de React para que el slider se mueva
            setVolume(clampedVol);

            if (step >= steps) {
                clearInterval(fadeIntervalRef.current!);
                fadeIntervalRef.current = null;
                if (audioRef.current) audioRef.current.volume = targetVolume;
                setVolume(targetVolume); // Asegurar valor final exacto
            }
        }, stepTime);
    }, []);

    // Cambiar volumen manualmente (sin fade)
    const setMusicVolume = useCallback((newVolume: number) => {
        if (audioRef.current) {
            audioRef.current.volume = newVolume;
            setVolume(newVolume);
        }
    }, []);

    const togglePlayPause = useCallback(() => {
        if (!audioRef.current) return;
        if (isPlaying) {
            audioRef.current.pause();
        } else {
            audioRef.current.play();
        }
        setIsPlaying(!isPlaying);
    }, [isPlaying]);

    return { isPlaying, volume, setMusicVolume, togglePlayPause, fadeVolume };
}