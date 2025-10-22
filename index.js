import init, { Pokemon, Move, MoveCategory, Type, Stat, calculate_damage } from './pkg/pkmn_damage_calc.js';

const TYPE_ICON_URLS = {
    normal: 'https://raw.githubusercontent.com/partywhale/pokemon-type-icons/main/icons/normal.svg',
    fire: 'https://raw.githubusercontent.com/partywhale/pokemon-type-icons/main/icons/fire.svg',
    water: 'https://raw.githubusercontent.com/partywhale/pokemon-type-icons/main/icons/water.svg',
    grass: 'https://raw.githubusercontent.com/partywhale/pokemon-type-icons/main/icons/grass.svg',
    electric: 'https://raw.githubusercontent.com/partywhale/pokemon-type-icons/main/icons/electric.svg',
    ice: 'https://raw.githubusercontent.com/partywhale/pokemon-type-icons/main/icons/ice.svg',
    fighting: 'https://raw.githubusercontent.com/partywhale/pokemon-type-icons/main/icons/fighting.svg',
    poison: 'https://raw.githubusercontent.com/partywhale/pokemon-type-icons/main/icons/poison.svg',
    ground: 'https://raw.githubusercontent.com/partywhale/pokemon-type-icons/main/icons/ground.svg',
    flying: 'https://raw.githubusercontent.com/partywhale/pokemon-type-icons/main/icons/flying.svg',
    psychic: 'https://raw.githubusercontent.com/partywhale/pokemon-type-icons/main/icons/psychic.svg',
    bug: 'https://raw.githubusercontent.com/partywhale/pokemon-type-icons/main/icons/bug.svg',
    rock: 'https://raw.githubusercontent.com/partywhale/pokemon-type-icons/main/icons/rock.svg',
    ghost: 'https://raw.githubusercontent.com/partywhale/pokemon-type-icons/main/icons/ghost.svg',
    dragon: 'https://raw.githubusercontent.com/partywhale/pokemon-type-icons/main/icons/dragon.svg',
    dark: 'https://raw.githubusercontent.com/partywhale/pokemon-type-icons/main/icons/dark.svg',
    steel: 'https://raw.githubusercontent.com/partywhale/pokemon-type-icons/main/icons/steel.svg',
    fairy: 'https://raw.githubusercontent.com/partywhale/pokemon-type-icons/main/icons/fairy.svg',
};

const TYPE_MAP = { 
    'normal': Type.Normal, 'fire': Type.Fire, 'water': Type.Water, 'grass': Type.Grass, 'electric': Type.Electric, 
    'ice': Type.Ice, 'fighting': Type.Fighting, 'poison': Type.Poison, 'ground': Type.Ground, 'flying': Type.Flying, 
    'psychic': Type.Psychic, 'bug': Type.Bug, 'rock': Type.Rock, 'ghost': Type.Ghost, 'dragon': Type.Dragon, 
    'dark': Type.Dark, 'steel': Type.Steel, 'fairy': Type.Fairy 
};

let pokemonListForValidation = [];
let currentAttacker = {};
let currentDefender = {};

// Reusable function to update a pokemon panel
async function updatePokemonPanel(pokemonName, panelElements) {
    if (!pokemonListForValidation.includes(pokemonName)) {
        // Clear fields if name is not valid
        panelElements.sprite.src = '';
        panelElements.dexId.textContent = '';
        panelElements.type1Img.src = '';
        panelElements.type2Img.src = '';
        return null;
    }

    try {
        const response = await fetch(`https://pokeapi.co/api/v2/pokemon/${pokemonName.split(' - ')[1].toLowerCase()}`);
        const data = await response.json();

        const speciesResponse = await fetch(data.species.url);
        const speciesData = await speciesResponse.json();
        const generation = speciesData.generation.name.split('-')[1].toUpperCase();

        panelElements.sprite.src = data.sprites.front_default;
        panelElements.dexId.textContent = `#${data.id} (Gen ${generation})`;
        
        const type1Name = data.types[0].type.name;
        panelElements.type1Img.src = TYPE_ICON_URLS[type1Name];

        if (data.types[1]) {
            const type2Name = data.types[1].type.name;
            panelElements.type2Img.src = TYPE_ICON_URLS[type2Name];
            panelElements.type2Img.style.display = 'inline';
        } else {
            panelElements.type2Img.src = '';
            panelElements.type2Img.style.display = 'none';
        }

        panelElements.ability.textContent = data.abilities.filter(a => !a.is_hidden).map(a => a.ability.name).join(', ');

        let total = 0;
        data.stats.forEach(stat => {
            const statValue = stat.base_stat;
            total += statValue;
            panelElements.stats[stat.stat.name].textContent = statValue;
        });
        panelElements.stats.total.textContent = total;
        return data; // Return the fetched data

    } catch (error) {
        console.error(`Failed to fetch data for ${pokemonName}:`, error);
        return null;
    }
}

function setupEvValidation(evInputs, totalSpan) {
    function updateEvTotal() {
        const total = evInputs.reduce((sum, input) => sum + parseInt(input.value || 0), 0);
        totalSpan.textContent = total;
        totalSpan.style.color = total > 510 ? 'red' : 'black';
    }
    evInputs.forEach(input => input.addEventListener('input', updateEvTotal));
}

async function run() {
    await init();

    // --- Get all UI element references ---
    const calculateBtn = document.getElementById('calculate-btn');
    const resultDiv = document.getElementById('result');
    const critCheckbox = document.getElementById('crit-checkbox');
    const movePower = document.getElementById('move-power');
    const pokemonList = document.getElementById('pokemon-list');

    const attackerElements = {
        input: document.getElementById('atk-pokemon-input'),
        sprite: document.getElementById('atk-sprite'),
        dexId: document.getElementById('atk-dex-id'),
        type1Img: document.getElementById('atk-type1'),
        type2Img: document.getElementById('atk-type2'),
        ability: document.getElementById('atk-ability'),
        level: document.getElementById('atk-level'),
        stats: {
            hp: document.getElementById('atk-hp'),
            attack: document.getElementById('atk-attack'),
            defense: document.getElementById('atk-defense'),
            'special-attack': document.getElementById('atk-sp-attack'),
            'special-defense': document.getElementById('atk-sp-defense'),
            speed: document.getElementById('atk-speed'),
            total: document.getElementById('atk-total'),
        },
        evInputs: Array.from(document.querySelectorAll('[id^="atk-ev-"]')),
        ivInputs: Array.from(document.querySelectorAll('[id^="atk-iv-"]')),
        evTotal: document.getElementById('atk-ev-total'),
    };

    const defenderElements = {
        input: document.getElementById('def-pokemon-input'),
        sprite: document.getElementById('def-sprite'),
        dexId: document.getElementById('def-dex-id'),
        type1Img: document.getElementById('def-type1'),
        type2Img: document.getElementById('def-type2'),
        ability: document.getElementById('def-ability'),
        level: document.getElementById('def-level'),
        stats: {
            hp: document.getElementById('def-hp'),
            attack: document.getElementById('def-attack'),
            defense: document.getElementById('def-defense'),
            'special-attack': document.getElementById('def-sp-attack'),
            'special-defense': document.getElementById('def-sp-defense'),
            speed: document.getElementById('def-speed'),
            total: document.getElementById('def-total'),
        },
        evInputs: Array.from(document.querySelectorAll('[id^="def-ev-"]')),
        ivInputs: Array.from(document.querySelectorAll('[id^="def-iv-"]')),
        evTotal: document.getElementById('def-ev-total'),
    };

    // --- Populate Pokémon Datalist ---
    try {
        const response = await fetch('https://pokeapi.co/api/v2/pokemon?limit=1302');
        const data = await response.json();
        for (const pokemon of data.results) {
            const parts = pokemon.url.split('/');
            const id = parts[parts.length - 2];
            const name = pokemon.name.charAt(0).toUpperCase() + pokemon.name.slice(1);
            const displayText = `#${id} - ${name}`;

            const option = document.createElement('option');
            option.value = displayText;
            pokemonList.appendChild(option);
            pokemonListForValidation.push(displayText);
        }
    } catch (error) {
        console.error('Failed to fetch Pokémon list:', error);
    }

    // --- Setup Event Listeners ---
    setupEvValidation(attackerElements.evInputs, attackerElements.evTotal);
    setupEvValidation(defenderElements.evInputs, defenderElements.evTotal);

    attackerElements.input.addEventListener('input', async (e) => { 
        currentAttacker = await updatePokemonPanel(e.target.value, attackerElements) || currentAttacker;
    });
    defenderElements.input.addEventListener('input', async (e) => { 
        currentDefender = await updatePokemonPanel(e.target.value, defenderElements) || currentDefender;
    });

    calculateBtn.addEventListener('click', () => {
        if (!currentAttacker.stats || !currentDefender.stats) return;

        const getStats = (panelElements, pokemonData) => {
            const statNames = ['hp', 'attack', 'defense', 'special-attack', 'special-defense', 'speed'];
            const stats = {};
            statNames.forEach((name, i) => {
                const base = parseInt(pokemonData.stats.find(s => s.stat.name === name).base_stat);
                const ev = parseInt(panelElements.evInputs[i].value);
                const iv = parseInt(panelElements.ivInputs[i].value);
                stats[name.replace('-','_')] = new Stat(base, ev, iv);
            });
            return stats;
        };

        const atkStats = getStats(attackerElements, currentAttacker);
        const defStats = getStats(defenderElements, currentDefender);

        const atkType1 = TYPE_MAP[currentAttacker.types[0].type.name];
        const atkType2 = currentAttacker.types[1] ? TYPE_MAP[currentAttacker.types[1].type.name] : undefined;
        const attacker = new Pokemon(parseInt(attackerElements.level.value), atkStats.hp, atkStats.attack, atkStats.defense, atkStats.special_attack, atkStats.special_defense, atkStats.speed, atkType1, atkType2);

        const defType1 = TYPE_MAP[currentDefender.types[0].type.name];
        const defType2 = currentDefender.types[1] ? TYPE_MAP[currentDefender.types[1].type.name] : undefined;
        const defender = new Pokemon(parseInt(defenderElements.level.value), defStats.hp, defStats.attack, defStats.defense, defStats.special_attack, defStats.special_defense, defStats.speed, defType1, defType2);

        // For now, move is still hardcoded
        const used_move = new Move(parseInt(movePower.value), Type.Fire, MoveCategory.Special);

        const is_critical = critCheckbox.checked;

        const damage = calculate_damage(attacker, defender, used_move, is_critical);

        resultDiv.textContent = `Calculated Damage: ${damage}`;
    });
}

run();
