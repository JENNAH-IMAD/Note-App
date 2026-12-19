import { useEffect, useRef } from 'react';
import {
  AdditiveBlending, BufferAttribute, BufferGeometry, Points, PerspectiveCamera, Scene, ShaderMaterial, WebGLRenderer,
} from 'three';

/**
 * The voice as a sphere of light: a few thousand aurora points that breathe like a
 * waveform and lean toward the pointer. WebGL, paused off screen, still for reduced motion.
 */
export default function VoiceOrb() {
  const host = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const el = host.current;
    if (!el) return;
    const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
    let renderer: WebGLRenderer;
    try {
      renderer = new WebGLRenderer({ antialias: true, alpha: true, powerPreference: 'low-power' });
    } catch {
      return; // No WebGL: the CSS glow behind the hero stays on its own.
    }
    renderer.setPixelRatio(Math.min(devicePixelRatio, 2));
    el.appendChild(renderer.domElement);

    const scene = new Scene();
    const camera = new PerspectiveCamera(40, 1, 0.1, 100);
    camera.position.z = 5.2;

    // Fibonacci sphere: evenly spread points, no clumps at the poles.
    const count = 5200;
    const pos = new Float32Array(count * 3);
    const seed = new Float32Array(count);
    const golden = Math.PI * (3 - Math.sqrt(5));
    for (let i = 0; i < count; i++) {
      const y = 1 - (i / (count - 1)) * 2;
      const r = Math.sqrt(1 - y * y);
      const t = golden * i;
      pos.set([Math.cos(t) * r, y, Math.sin(t) * r], i * 3);
      seed[i] = Math.random();
    }
    const geo = new BufferGeometry();
    geo.setAttribute('position', new BufferAttribute(pos, 3));
    geo.setAttribute('seed', new BufferAttribute(seed, 1));

    const mat = new ShaderMaterial({
      transparent: true,
      depthWrite: false,
      blending: AdditiveBlending,
      uniforms: { time: { value: 0 }, scale: { value: renderer.getPixelRatio() } },
      vertexShader: /* glsl */ `
        uniform float time; uniform float scale;
        attribute float seed;
        varying vec3 vColor; varying float vAlpha;
        vec3 aurora(float t) {
          vec3 a = vec3(0.243, 0.482, 0.980), b = vec3(0.478, 0.361, 0.980);
          vec3 c = vec3(0.851, 0.357, 0.816), d = vec3(1.0, 0.541, 0.298);
          return t < 0.35 ? mix(a, b, t / 0.35) : t < 0.68 ? mix(b, c, (t - 0.35) / 0.33) : mix(c, d, (t - 0.68) / 0.32);
        }
        void main() {
          vec3 p = position;
          // A spoken waveform running around the sphere, plus a slow breath.
          float wave = sin(p.y * 6.0 + time * 1.6) * cos(atan(p.z, p.x) * 3.0 - time * 0.9);
          float breath = 0.06 * sin(time * 0.8 + seed * 6.283);
          p *= 1.0 + 0.11 * wave + breath;
          vec4 mv = modelViewMatrix * vec4(p, 1.0);
          gl_Position = projectionMatrix * mv;
          gl_PointSize = (1.6 + 2.2 * seed) * scale * (4.0 / -mv.z);
          vColor = aurora(clamp(0.5 + 0.5 * atan(p.x, p.z) / 3.1416 * 0.9 + 0.1 * p.y, 0.0, 1.0));
          vAlpha = 0.35 + 0.65 * smoothstep(-1.2, 1.0, p.z);
        }`,
      fragmentShader: /* glsl */ `
        varying vec3 vColor; varying float vAlpha;
        void main() {
          float d = length(gl_PointCoord - 0.5);
          if (d > 0.5) discard;
          gl_FragColor = vec4(vColor, vAlpha * smoothstep(0.5, 0.0, d));
        }`,
    });
    const orb = new Points(geo, mat);
    scene.add(orb);

    const size = () => {
      const { clientWidth: w, clientHeight: h } = el;
      renderer.setSize(w, h, false);
      camera.aspect = w / Math.max(h, 1);
      camera.updateProjectionMatrix();
    };
    size();
    const ro = new ResizeObserver(size);
    ro.observe(el);

    // The orb leans toward the pointer, smoothly.
    const aim = { x: 0, y: 0 };
    const move = (e: PointerEvent) => {
      aim.x = (e.clientY / innerHeight - 0.5) * 0.5;
      aim.y = (e.clientX / innerWidth - 0.5) * 0.7;
    };
    addEventListener('pointermove', move, { passive: true });

    let raf = 0;
    let visible = true;
    const io = new IntersectionObserver(([e]) => {
      visible = e.isIntersecting;
      if (visible && !calm) loop();
    });
    io.observe(el);
    const start = performance.now();
    const frame = () => {
      const t = (performance.now() - start) / 1000;
      mat.uniforms.time.value = calm ? 1.2 : t;
      orb.rotation.y += ((calm ? 0.4 : t * 0.12) + aim.y - orb.rotation.y) * 0.05;
      orb.rotation.x += (aim.x - orb.rotation.x) * 0.05;
      renderer.render(scene, camera);
    };
    const loop = () => {
      cancelAnimationFrame(raf);
      const tick = () => {
        if (!visible) return;
        frame();
        raf = requestAnimationFrame(tick);
      };
      tick();
    };
    if (calm) frame();
    else loop();

    return () => {
      cancelAnimationFrame(raf);
      io.disconnect();
      ro.disconnect();
      removeEventListener('pointermove', move);
      geo.dispose();
      mat.dispose();
      renderer.dispose();
      renderer.domElement.remove();
    };
  }, []);

  return <div ref={host} className="voice-orb" aria-hidden="true" />;
}
