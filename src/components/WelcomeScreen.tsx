import { useTranslation } from "react-i18next";
import { FiFolder } from "react-icons/fi";

interface WelcomeScreenProps {
  onOpen: () => void;
  loading: boolean;
}

export function WelcomeScreen({ onOpen, loading }: WelcomeScreenProps) {
  const { t } = useTranslation();
  return (
    <div className="flex-1 flex items-center justify-center bg-bo-black relative overflow-hidden">
      {/* Capa de fondo con textura de sangre y desgaste */}
      <div className="absolute inset-0 opacity-20 pointer-events-none"
        style={{
          backgroundImage: `url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 200 200'%3E%3Cpath fill='%238B0000' d='M50,80 Q55,70 65,75 T75,90 Q70,100 60,95 T50,80Z M120,40 Q130,30 140,40 T145,60 Q135,70 125,65 T120,40Z M30,150 Q45,140 55,150 T50,170 Q35,175 25,165 T30,150Z M160,130 Q170,120 180,130 T175,150 Q165,155 155,145 T160,130Z'/%3E%3C/svg%3E")`,
          backgroundRepeat: 'repeat',
          backgroundSize: '120px',
          opacity: 0.15
        }} />

      {/* Patrón de grietas estilo mapa de Zombies */}
      <div className="absolute inset-0 opacity-[0.08] pointer-events-none"
        style={{
          backgroundImage: `radial-gradient(circle at 20% 35%, rgba(100,0,0,0.4) 2px, transparent 2px),
                              radial-gradient(circle at 80% 70%, rgba(100,0,0,0.3) 1px, transparent 2px)`,
          backgroundSize: '40px 40px, 30px 30px'
        }} />

      {/* Efecto de ruido analógico / grano de película */}
      <div className="absolute inset-0 opacity-20 pointer-events-none"
        style={{
          backgroundImage: `url("data:image/svg+xml,%3Csvg viewBox='0 0 400 400' xmlns='http://www.w3.org/2000/svg'%3E%3Cfilter id='noise'%3E%3CfeTurbulence type='fractalNoise' baseFrequency='0.9' numOctaves='3' /%3E%3C/filter%3E%3Crect width='100%25' height='100%25' filter='url(%23noise)' opacity='0.5' /%3E%3C/svg%3E")`,
          backgroundRepeat: 'repeat',
          backgroundSize: '200px'
        }} />

      {/* Líneas de barricada / estilo militar */}
      <div className="absolute inset-0 opacity-[0.04] pointer-events-none"
        style={{
          backgroundImage: `repeating-linear-gradient(45deg, #000 0px, #000 2px, transparent 2px, transparent 8px)`,
        }} />

      {/* Efecto de viñeta oscura en bordes */}
      <div className="absolute inset-0 shadow-inner pointer-events-none"
        style={{ boxShadow: 'inset 0 0 120px rgba(0,0,0,0.8)' }} />

      <div className="text-center z-10 space-y-6 relative">
        {/* Logo estilo Caja Misteriosa + resplandor verdoso */}
        <div className="mx-auto w-28 h-28 rounded-full bg-gradient-to-br from-black via-bo-orange/30 to-bo-orange-dark
                        flex items-center justify-center relative
                        border-2 border-bo-orange/70 shadow-[0_0_20px_rgba(255,80,0,0.6)]">
          {/* Anillo zombi alrededor del logo */}
          <div className="absolute inset-0 rounded-full border-2 border-bo-orange/30 animate-pulse"></div>
          <div className="absolute -inset-1 rounded-full border border-red-700/20 blur-sm"></div>
          <span className="text-black font-heading font-black text-4xl tracking-wider drop-shadow-[0_0_4px_#ff6600] mt-[6px]">BO2 <br />BO3</span>
          {/* Salpicadura de sangre pequeña */}
          <div className="absolute -bottom-2 -right-2 w-5 h-5 bg-red-800/70 rounded-full blur-[1px]"></div>
        </div>

        <div>
          <h1 className="font-heading font-black text-5xl text-bo-text tracking-[0.2em] 
                 drop-shadow-[0_0_8px_#ff4d00] relative inline-block">
            {t("welcome.title").split("|").pop()?.toUpperCase() || "SOUND STUDIO"}
            <span className="absolute -bottom-2 left-0 w-full h-[3px] bg-gradient-to-r from-transparent via-bo-orange to-transparent"></span>
          </h1>
          <p className="text-bo-text-dim text-sm mt-3 font-body tracking-wide uppercase">
            {t("welcome.subtitle")}
          </p>
          <div className="flex justify-center gap-2 mt-1">
            <span className="text-bo-text-muted text-[11px] font-mono bg-black/40 px-2 py-0.5 rounded-sm border-l-2 border-bo-orange">Black Ops II</span>
            <span className="text-bo-text-muted text-[11px] font-mono bg-black/40 px-2 py-0.5 rounded-sm border-l-2 border-bo-orange">Black Ops III</span>
            <span className="text-bo-text-muted text-[11px] font-mono bg-black/40 px-2 py-0.5 rounded-sm border-l-2 border-bo-orange">Infinite Warfare</span>
          </div>
        </div>

        <button
          id="btn-welcome-open"
          onClick={onOpen}
          disabled={loading}
          className="mx-auto px-8 py-3 bg-black/80 backdrop-blur-sm border-2 border-bo-orange
             text-bo-orange font-heading font-bold text-lg tracking-widest
             hover:bg-bo-orange hover:text-black hover:shadow-[0_0_15px_#ff6600]
             transition-all duration-200 transform hover:scale-105
             disabled:opacity-50 disabled:cursor-not-allowed disabled:transform-none
             flex items-center gap-3 group relative overflow-hidden rounded-sm"
        >
          <span className="absolute inset-0 w-full h-full bg-gradient-to-r from-bo-orange/0 via-bo-orange/20 to-bo-orange/0 translate-x-[-100%] group-hover:translate-x-[100%] transition-transform duration-700"></span>
          <FiFolder className="text-xl group-hover:text-black transition-colors" />
          <span className="uppercase">{loading ? t("statusBar.processing") : t("welcome.open")}</span>
        </button>

        <p className="text-bo-text-muted text-xs font-mono tracking-wider flex items-center justify-center gap-2">
          <span className="inline-block w-2 h-2 bg-red-700 rounded-full animate-pulse"></span>
          OR DRAG AND DROP A .SABS / .SABL FILE HERE
          <span className="inline-block w-2 h-2 bg-red-700 rounded-full animate-pulse"></span>
        </p>

        {/* Elemento decorativo: "cuchillo" zombi */}
        <div className="absolute -bottom-10 -left-10 w-20 h-20 opacity-20 rotate-45 pointer-events-none">
          <div className="w-full h-full border-r-4 border-bo-orange"></div>
        </div>
        <div className="absolute -top-10 -right-10 w-24 h-24 opacity-20 -rotate-12 pointer-events-none">
          <div className="w-full h-full border-l-4 border-red-800 rounded-full"></div>
        </div>
      </div>
    </div>
  );
}