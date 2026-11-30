export interface WorkItem {
  id: string;
  index: string;
  title: string;
  category: string;
  year: string;
  summary: string;
  stack: string[];
  thumbnail: string;
  status: string;
}

export const site = {
  brand: 'arkk.dev',
  title: 'arkk.dev — Perfect Imperfection | Creative Developer & Game Programmer',
  description:
    'User Experience-first game developer and creative programmer based in Bandung, Indonesia. Building interactive websites, branded games, and playable experiences for teams worldwide.',
  canonical: 'https://www.arkk.dev/',
  email: 'work@arkk.dev',
  location: 'Bandung, Indonesia. Working with teams worldwide.',
  availability: 'Remote, GMT+7, flexible hours for EU/US teams',
  languages: 'English & Bahasa Indonesia',
  githubUrl: 'https://github.com/snailsquid',
  linkedinUrl: 'https://www.linkedin.com/in/arkandhiya-ibrahim-dewantara-576059235',
  bioUrl: 'https://github.com/snailsquid',
};

export const heroCopy = {
  lead: 'A touch of artistic taste in building technology',
  subleadBold: 'Creative developer',
  subleadRest: 'for interactive web, branded games & playable experiences',
};

export const about = {
  heading: '/home/ark',
  descCommand: '$ cat ~/.config/desc.txt',
  descOutput: 'User Experience-first game developer and creative programmer',
  rolesCommand: '$ ls /bin/roles',
  roles: [
    'game-programmer',
    'creative-developer',
    'frontend-programmer',
    'software-engineer',
  ],
};

export const services = [
  'Interactive websites',
  'Branded games',
  'Creative prototypes',
];

export const selectedWork: WorkItem[] = [
  {
    id: 'kinetic-web-atlas',
    index: '01',
    title: 'Kinetic Web Atlas',
    category: 'Interactive Web',
    year: '2026',
    summary:
      'Spatial editorial microsite combining custom WebGL typography, tactile scroll choreography, and sub-second static delivery.',
    stack: ['Astro', 'WebGL', 'TypeScript', 'GLSL'],
    thumbnail: '/images/work-1.png',
    status: 'Prototype',
  },
  {
    id: 'horizon-drift-arcade',
    index: '02',
    title: 'Horizon Drift Arcade',
    category: 'Branded Game',
    year: '2026',
    summary:
      'Browser-first retro campaign racer built for mobile and desktop social launches with instant play and leaderboard telemetry.',
    stack: ['HTML5 Canvas', 'WebAudio', 'TypeScript'],
    thumbnail: '/images/work-2.png',
    status: 'Prototype',
  },
  {
    id: 'monolith-sandbox',
    index: '03',
    title: 'Monolith Sandbox',
    category: 'Playable Experience',
    year: '2025',
    summary:
      'Isometric interactive toy where visitors assemble architectural soundscapes with tactile physics and zero-friction controls.',
    stack: ['Three.js', 'Physics', 'Procedural Audio'],
    thumbnail: '/images/work-3.png',
    status: 'Prototype',
  },
  {
    id: 'moire-field-synth',
    index: '04',
    title: 'Moiré Field Synth',
    category: 'Creative Prototype',
    year: '2025',
    summary:
      'Real-time 1-bit dithering and interference pattern lab exploring risograph print aesthetics inside GPU fragment shaders.',
    stack: ['WebGPU', 'WGSL', 'Dithering'],
    thumbnail: '/images/work-4.png',
    status: 'Prototype',
  },
];
