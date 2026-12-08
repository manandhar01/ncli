// Auto-generated file. Do not edit manually.

import { ItemController } from './controllers/item.controller';
import { ItemCategoryEntity } from './entities/item.category.entity';
import { ItemEntity } from './entities/item.entity';
import { Unit } from './enums/unit.enum';
import { BrokenJob } from './jobs/broken.job';
import { ItemCategoryJob } from './jobs/item.category.job';
import { ItemJob } from './jobs/item.job';
import { ItemHelperService } from './services/item.service';
import { ItemService } from './services/item.service';

export const inventoryModuleComponents = {
    controllers: [ItemController],
    dtos: [],
    entities: [ItemCategoryEntity, ItemEntity],
    enums: [Unit],
    guards: [],
    jobs: [BrokenJob, ItemCategoryJob, ItemJob],
    libraries: [],
    services: [ItemHelperService, ItemService],
    strategies: [],
    subscribers: [],
};
