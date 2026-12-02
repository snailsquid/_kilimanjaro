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
  url: string;
}

export const site = {
  brand: 'arkk.dev',
  title: 'arkk.dev — Perfect Imperfection | Creative Developer & Game Programmer',
  description:
    'User Experience-first game developer and creative programmer. Building interactive websites, branded games, and playable experiences for teams worldwide.',
  canonical: 'https://arkk.dev/',
  email: 'work@arkk.dev',
  availability: 'Remote, GMT+7, flexible hours for EU/US teams',
  languages: 'English & Bahasa Indonesia',
  githubUrl: 'https://github.com/snailsquid',
  itchUrl: 'https://snailsquid.itch.io/',
  linkedinUrl: 'https://www.linkedin.com/in/arkandhiya-ibrahim-dewantara-576059235',
};

export const heroCopy = {
  lead: 'A touch of artistic taste in building technology',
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
  services: [
    'Interactive websites',
    'Branded games',
    'Creative prototypes',
  ],
};

export const selectedWork: WorkItem[] = [
  {
    id: '2028',
    index: '01',
    title: '2028',
    category: 'Puzzle / Simulation',
    year: '2026',
    summary:
      'Welcome! Please declare your belongings. A low-poly 3D management and inspection puzzle game built for GameJam+ 26/27 Indonesia.',
    stack: ['Windows', '3D', 'Low-poly', 'GameJam+ 26/27'],
    thumbnail: '/images/work-2028.png',
    status: 'Released',
    url: 'https://maruusal.itch.io/2028',
  },
  {
    id: 'disspectral',
    index: '02',
    title: 'Disspectral',
    category: 'Detective / Visual Novel',
    year: '2026',
    summary:
      'Step into rookie FBI special agent Lucas’s first case investigating the murder of rising star Florence in a branching detective visual novel with 4 endings.',
    stack: ['Windows', 'Linux', 'Detective', 'Visual Novel'],
    thumbnail: '/images/work-disspectral.png',
    status: 'In Development',
    url: 'https://jambee-hive.itch.io/disspectral',
  },
  {
    id: 'abreacadabrick',
    index: '03',
    title: 'Abreacadabrick',
    category: 'Interactive Fiction',
    year: '2026',
    summary:
      'Break those bricks! No, everything? A singleplayer interactive fiction game crafted for Garena Game Jam #3.',
    stack: ['Singleplayer', 'Interactive Fiction', 'Garena Game Jam #3'],
    thumbnail: '/images/work-abreacadabrick.png',
    status: 'Released',
    url: 'https://clammia.itch.io/abreacadabrick',
  },
  {
    id: 'democracheese',
    index: '04',
    title: 'DemocraCheese',
    category: 'Browser Game',
    year: '2025',
    summary:
      'Democracy? Yeah right. A playful browser-based Unity game created with JamBee Hive for GameJam+ 25/26 Indonesia.',
    stack: ['Unity', 'HTML5', 'GameJam+ 25/26'],
    thumbnail: '/images/work-democracheese.png',
    status: 'Released',
    url: 'https://snailsquid.itch.io/democracheese',
  },
  {
    id: 'duck-shoot',
    index: '05',
    title: 'Duck Shoot',
    category: 'Arcade / Simulation',
    year: '2025',
    summary:
      'Ready, set, SHOOT! A first-person arcade shooting simulation developed for GAMESEED 2025 Student.',
    stack: ['Windows', 'Arcade', 'First-Person', 'GAMESEED 2025'],
    thumbnail: '/images/work-duck-shoot.png',
    status: 'In Development',
    url: 'https://clammia.itch.io/184-jambee-student-duck-shoot',
  },
];
