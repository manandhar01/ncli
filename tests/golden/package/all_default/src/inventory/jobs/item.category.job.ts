import { Injectable } from '@nestjs/common';
import {
    CommonJob,
    DatabaseEventDto,
    QueueService,
} from '@lumivyatechnology/nest-core';
import { ItemCategoryEntity } from '../entities/item.category.entity';

@Injectable()
export class ItemCategoryJob extends CommonJob {
    constructor(protected readonly queueService: QueueService) {
        super('');
    }

    async handle(evt: DatabaseEventDto<ItemCategoryEntity>) {
        return evt.entity;
    }
}
