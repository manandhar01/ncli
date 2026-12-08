import { DataSource, EventSubscriber } from 'typeorm';
import { Auth, CommonSubscriber } from '@lumivyatechnology/nest-core';
import { ItemCategoryEntity } from '../entities/item.category.entity';
import { ItemCategoryJob } from '../jobs/item.category.job';

@EventSubscriber()
export class ItemCategorySubscriber extends CommonSubscriber<ItemCategoryEntity> {
    constructor(
        protected readonly auth: Auth,
        protected readonly dataSource: DataSource,
        protected readonly entityJob: ItemCategoryJob,
    ) {
        super(auth);
        dataSource.subscribers.push(this);
    }

    listenTo() {
        return ItemCategoryEntity;
    }
}
